use std::collections::VecDeque;
use std::time::Duration;

use windows::core::{GUID, Interface};
use windows::Win32::Graphics::Direct3D11::{ID3D11Device, ID3D11Texture2D};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::Variant::VARIANT;

use super::convert::{Bgra2Nv12, SourceArea};
use super::{EncodedSample, ParameterSets, RecorderError, Result, VideoConfig};

const HNS_PER_SEC: i64 = 10_000_000;

pub struct MfH264Encoder {
    transform: IMFTransform,
    input_stream_id: u32,
    output_stream_id: u32,
    cfg: VideoConfig,
    params: ParameterSets,
    started: bool,
    converter: Bgra2Nv12,
    pending_times: VecDeque<Duration>,
}

impl MfH264Encoder {
    pub fn new(device: &ID3D11Device, cfg: VideoConfig) -> Result<Self> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            MFStartup(MF_VERSION, MFSTARTUP_FULL)?;

            let (transform, activate) = enumerate_h264_encoder()?;
            let (input_id, output_id) = stream_ids(&transform)?;

            configure_encoder(&transform, &cfg);
            set_output_type(&transform, output_id, &cfg)?;
            set_input_type(&transform, input_id, &cfg)?;
            let converter = Bgra2Nv12::new(device, cfg.width, cfg.height)?;
            drop(activate);

            Ok(Self {
                transform,
                input_stream_id: input_id,
                output_stream_id: output_id,
                cfg,
                params: ParameterSets::default(),
                started: false,
                converter,
                pending_times: VecDeque::new(),
            })
        }
    }

    pub fn parameter_sets(&self) -> &ParameterSets {
        &self.params
    }

    fn ensure_started(&mut self) -> Result<()> {
        if self.started {
            return Ok(());
        }
        unsafe {
            self.transform
                .ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
            self.transform
                .ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;
        }
        self.started = true;
        Ok(())
    }

    pub fn encode(
        &mut self,
        texture: &ID3D11Texture2D,
        area: SourceArea,
        timestamp: Duration,
        out: &mut Vec<EncodedSample>,
    ) -> Result<()> {
        self.ensure_started()?;
        let sample = self.build_sample(texture, area, timestamp)?;
        unsafe {
            if let Err(error) = self.transform.ProcessInput(self.input_stream_id, &sample, 0) {
                return Err(error.into());
            }
        }
        self.pending_times.push_back(timestamp);
        loop {
            match self.pull_output(out) {
                Ok(true) => continue,
                Ok(false) => break,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    pub fn drain(&mut self, out: &mut Vec<EncodedSample>) -> Result<()> {
        if !self.started {
            return Ok(());
        }
        unsafe {
            self.transform
                .ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0)?;
        }
        loop {
            match self.pull_output(out) {
                Ok(true) => continue,
                Ok(false) => break,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    fn build_sample(
        &mut self,
        texture: &ID3D11Texture2D,
        area: SourceArea,
        timestamp: Duration,
    ) -> Result<IMFSample> {
        let len = self.cfg.width as usize * self.cfg.height as usize * 3 / 2;
        unsafe {
            let buffer = MFCreateMemoryBuffer(len as u32)?;
            let mut ptr: *mut u8 = std::ptr::null_mut();
            let mut max_len = 0u32;
            buffer.Lock(&mut ptr, Some(&mut max_len), None)?;
            self.converter
                .convert(texture, area, self.cfg.saturation, ptr)?;
            buffer.Unlock()?;
            buffer.SetCurrentLength(len as u32)?;

            let sample = MFCreateSample()?;
            sample.AddBuffer(&buffer)?;
            let hns = (timestamp.as_nanos() as i64) / 100;
            sample.SetSampleTime(hns)?;
            sample.SetSampleDuration(HNS_PER_SEC / self.cfg.fps.max(1) as i64)?;
            Ok(sample)
        }
    }

    fn pull_output(&mut self, out: &mut Vec<EncodedSample>) -> Result<bool> {
        unsafe {
            let stream_info = self
                .transform
                .GetOutputStreamInfo(self.output_stream_id)?;
            let provides_samples = (stream_info.dwFlags
                & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0
                    | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0) as u32)
                != 0;

            let mut output = MFT_OUTPUT_DATA_BUFFER::default();
            output.dwStreamID = self.output_stream_id;
            if !provides_samples {
                let sample = MFCreateSample()?;
                let buf = MFCreateMemoryBuffer(stream_info.cbSize.max(1))?;
                sample.AddBuffer(&buf)?;
                output.pSample = std::mem::ManuallyDrop::new(Some(sample));
            }

            let mut status: u32 = 0;
            let mut buffers = [output];
            let hr = self.transform.ProcessOutput(0, &mut buffers, &mut status);
            match hr {
                Ok(()) => {
                    let produced = std::mem::ManuallyDrop::take(&mut buffers[0].pSample);
                    if let Some(sample) = produced {
                        self.emit_sample(&sample, out)?;
                    }
                    Ok(true)
                }
                Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => {
                    let _ = std::mem::ManuallyDrop::take(&mut buffers[0].pSample);
                    Ok(false)
                }
                Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                    let _ = std::mem::ManuallyDrop::take(&mut buffers[0].pSample);
                    set_output_type(&self.transform, self.output_stream_id, &self.cfg)?;
                    Ok(false)
                }
                Err(e) => {
                    let _ = std::mem::ManuallyDrop::take(&mut buffers[0].pSample);
                    Err(RecorderError::Windows(e))
                }
            }
        }
    }

    fn emit_sample(&mut self, sample: &IMFSample, out: &mut Vec<EncodedSample>) -> Result<()> {
        unsafe {
            let is_keyframe = sample
                .GetUINT32(&MFSampleExtension_CleanPoint)
                .map(|v| v != 0)
                .unwrap_or(false);
            let fallback = sample.GetSampleTime().unwrap_or(0).max(0) as u64;
            let timestamp = self.pending_times.pop_front().unwrap_or_else(|| {
                Duration::from_nanos(fallback * 100)
            });

            let buffer = sample.ConvertToContiguousBuffer()?;
            let mut ptr: *mut u8 = std::ptr::null_mut();
            let mut len: u32 = 0;
            buffer.Lock(&mut ptr, None, Some(&mut len))?;
            let data = std::slice::from_raw_parts(ptr, len as usize).to_vec();
            let _ = buffer.Unlock();

            if self.params.sps.is_empty() && is_keyframe {
                self.params = extract_parameter_sets(&data);
            }

            out.push(EncodedSample {
                data,
                timestamp,
                is_keyframe,
            });
        }
        Ok(())
    }
}

impl Drop for MfH264Encoder {
    fn drop(&mut self) {
        unsafe {
            let _ = self
                .transform
                .ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
            let _ = self
                .transform
                .ProcessMessage(MFT_MESSAGE_NOTIFY_END_STREAMING, 0);
            let _ = self.transform.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, 0);
            let _ = MFShutdown();
        }
    }
}

unsafe fn enumerate_h264_encoder() -> Result<(IMFTransform, IMFActivate)> {
    let output_info = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_H264,
    };
    let flags = MFT_ENUM_FLAG_SYNCMFT
        | MFT_ENUM_FLAG_TRANSCODE_ONLY
        | MFT_ENUM_FLAG_SORTANDFILTER;
    let mut activates: *mut Option<IMFActivate> = std::ptr::null_mut();
    let mut count: u32 = 0;
    MFTEnumEx(
        MFT_CATEGORY_VIDEO_ENCODER,
        flags,
        None,
        Some(&output_info),
        &mut activates,
        &mut count,
    )?;
    if count == 0 || activates.is_null() {
        return Err(RecorderError::NoEncoderFound);
    }
    let slice = std::slice::from_raw_parts(activates, count as usize);
    let result = slice
        .iter()
        .flatten()
        .find_map(|act| act.ActivateObject::<IMFTransform>().ok().map(|t| (t, act.clone())));
    windows::Win32::System::Com::CoTaskMemFree(Some(activates as *const _));
    result.ok_or(RecorderError::NoEncoderFound)
}

unsafe fn stream_ids(transform: &IMFTransform) -> Result<(u32, u32)> {
    let mut input_ids = [0u32; 1];
    let mut output_ids = [0u32; 1];
    let _ = transform.GetStreamIDs(&mut input_ids, &mut output_ids);
    Ok((input_ids[0], output_ids[0]))
}

unsafe fn set_output_type(
    transform: &IMFTransform,
    output_id: u32,
    cfg: &VideoConfig,
) -> Result<()> {
    for profile in [eAVEncH264VProfile_High, eAVEncH264VProfile_Main] {
        let media_type = build_video_type(cfg, profile)?;
        if transform.SetOutputType(output_id, &media_type, 0).is_ok() {
            return Ok(());
        }
    }
    Err(RecorderError::TypeNegotiation("output type rejected".into()))
}

unsafe fn set_input_type(transform: &IMFTransform, input_id: u32, cfg: &VideoConfig) -> Result<()> {
    let media_type = MFCreateMediaType()?;
    media_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
    media_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12)?;
    set_frame_size(&media_type, cfg.width, cfg.height)?;
    set_ratio(&media_type, &MF_MT_FRAME_RATE, cfg.fps, 1)?;
    set_ratio(&media_type, &MF_MT_PIXEL_ASPECT_RATIO, 1, 1)?;
    let _ = media_type.SetUINT32(
        &MF_MT_INTERLACE_MODE,
        MFVideoInterlace_Progressive.0 as u32,
    );
    set_color_attributes(&media_type);
    transform
        .SetInputType(input_id, &media_type, 0)
        .map_err(|e| RecorderError::TypeNegotiation(format!("input: {e}")))?;
    Ok(())
}

unsafe fn set_color_attributes(media_type: &IMFMediaType) {
    let _ = media_type.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32);
    let _ = media_type.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32);
    let _ = media_type.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32);
    let _ = media_type.SetUINT32(
        &MF_MT_VIDEO_NOMINAL_RANGE,
        MFNominalRange_16_235.0 as u32,
    );
}

unsafe fn build_video_type(cfg: &VideoConfig, profile: eAVEncH264VProfile) -> Result<IMFMediaType> {
    let media_type = MFCreateMediaType()?;
    media_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
    media_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)?;
    media_type.SetUINT32(&MF_MT_AVG_BITRATE, cfg.bitrate)?;
    set_frame_size(&media_type, cfg.width, cfg.height)?;
    set_ratio(&media_type, &MF_MT_FRAME_RATE, cfg.fps, 1)?;
    set_ratio(&media_type, &MF_MT_PIXEL_ASPECT_RATIO, 1, 1)?;
    media_type.SetUINT32(
        &MF_MT_INTERLACE_MODE,
        MFVideoInterlace_Progressive.0 as u32,
    )?;
    media_type.SetUINT32(&MF_MT_MPEG2_PROFILE, profile.0 as u32)?;
    set_color_attributes(&media_type);
    Ok(media_type)
}

unsafe fn configure_encoder(transform: &IMFTransform, cfg: &VideoConfig) {
    let Ok(codec) = transform.cast::<ICodecAPI>() else {
        return;
    };
    let set_u32 = |key: &GUID, value: u32| {
        if codec.IsSupported(key).is_ok() {
            let variant = variant_u32(value);
            let _ = codec.SetValue(key, &variant);
        }
    };
    set_u32(
        &CODECAPI_AVEncCommonRateControlMode,
        eAVEncCommonRateControlMode_Quality.0 as u32,
    );
    set_u32(&CODECAPI_AVEncCommonQuality, cfg.quality.clamp(1, 100));
    set_u32(&CODECAPI_AVEncCommonQualityVsSpeed, 70);
    set_u32(&CODECAPI_AVEncMPVGOPSize, cfg.fps.max(1) * 2);
    set_u32(&CODECAPI_AVEncMPVDefaultBPictureCount, 0);
    if codec.IsSupported(&CODECAPI_AVEncH264CABACEnable).is_ok() {
        let variant = variant_bool(true);
        let _ = codec.SetValue(&CODECAPI_AVEncH264CABACEnable, &variant);
    }
}

fn variant_u32(value: u32) -> VARIANT {
    use windows::Win32::System::Variant::{VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_UI4};
    VARIANT {
        Anonymous: VARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                vt: VT_UI4,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: VARIANT_0_0_0 { ulVal: value },
            }),
        },
    }
}

fn variant_bool(value: bool) -> VARIANT {
    use windows::Win32::Foundation::VARIANT_BOOL;
    use windows::Win32::System::Variant::{VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_BOOL};
    let bool_value = if value { VARIANT_BOOL(-1) } else { VARIANT_BOOL(0) };
    VARIANT {
        Anonymous: VARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                vt: VT_BOOL,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: VARIANT_0_0_0 {
                    boolVal: bool_value,
                },
            }),
        },
    }
}

unsafe fn set_frame_size(mt: &IMFMediaType, w: u32, h: u32) -> Result<()> {
    mt.SetUINT64(&MF_MT_FRAME_SIZE, ((w as u64) << 32) | h as u64)?;
    Ok(())
}

unsafe fn set_ratio(mt: &IMFMediaType, key: *const GUID, num: u32, den: u32) -> Result<()> {
    mt.SetUINT64(&*key, ((num as u64) << 32) | den as u64)?;
    Ok(())
}

fn extract_parameter_sets(annex_b: &[u8]) -> ParameterSets {
    let mut params = ParameterSets::default();
    for nal in iter_annex_b_nals(annex_b) {
        if nal.is_empty() {
            continue;
        }
        match nal[0] & 0x1f {
            7 => params.sps = nal.to_vec(),
            8 => params.pps = nal.to_vec(),
            _ => {}
        }
    }
    params
}

fn iter_annex_b_nals(data: &[u8]) -> impl Iterator<Item = &[u8]> {
    let starts = find_nal_starts(data);
    let mut ranges = Vec::with_capacity(starts.len());
    for i in 0..starts.len() {
        let (body_start, _) = starts[i];
        let end = if i + 1 < starts.len() {
            starts[i + 1].0 - starts[i + 1].1
        } else {
            data.len()
        };
        ranges.push((body_start, end));
    }
    ranges.into_iter().map(move |(s, e)| &data[s..e])
}

fn find_nal_starts(data: &[u8]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 3 <= data.len() {
        if data[i] == 0 && data[i + 1] == 0 && data[i + 2] == 1 {
            out.push((i + 3, 3));
            i += 3;
        } else if i + 4 <= data.len()
            && data[i] == 0
            && data[i + 1] == 0
            && data[i + 2] == 0
            && data[i + 3] == 1
        {
            out.push((i + 4, 4));
            i += 4;
        } else {
            i += 1;
        }
    }
    out
}
