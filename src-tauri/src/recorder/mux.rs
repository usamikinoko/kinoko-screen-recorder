use std::path::Path;
use std::time::Duration;

use windows::Win32::Media::MediaFoundation::*;

use super::{EncodedSample, ParameterSets, RecorderError, Result, VideoConfig};

const HNS_PER_SEC: i64 = 10_000_000;

#[derive(Clone)]
pub struct AudioTrack {
    pub sample_rate: u32,
    pub channels: u16,
    pub asc: Vec<u8>,
    pub bitrate: u32,
}

pub struct Mp4Recorder {
    writer: Option<IMFSinkWriter>,
    path: std::path::PathBuf,
    stream_index: u32,
    audio_indices: Vec<u32>,
    audio_rates: Vec<u32>,
    fps: u32,
    finalized: bool,
}

unsafe impl Send for Mp4Recorder {}

impl Mp4Recorder {
    pub fn new(
        path: impl AsRef<Path>,
        cfg: &VideoConfig,
        params: &ParameterSets,
    ) -> Result<Self> {
        Self::with_audio(path, cfg, params, &[])
    }

    pub fn with_audio(
        path: impl AsRef<Path>,
        cfg: &VideoConfig,
        params: &ParameterSets,
        audio: &[AudioTrack],
    ) -> Result<Self> {
        unsafe {
            let _ = MFStartup(MF_VERSION, MFSTARTUP_FULL);
            let url = to_wide(path.as_ref());
            let attrs = create_mp4_attributes()?;
            let writer =
                MFCreateSinkWriterFromURL(windows::core::PCWSTR(url.as_ptr()), None, &attrs)?;

            let target_type = build_h264_type(cfg, params)?;
            let stream_index = writer.AddStream(&target_type)?;
            let input_type = build_h264_type(cfg, params)?;
            writer.SetInputMediaType(stream_index, &input_type, None)?;

            let mut audio_indices = Vec::new();
            let mut audio_rates = Vec::new();
            for track in audio {
                let aac_type = build_aac_type(track)?;
                let idx = writer.AddStream(&aac_type)?;
                let aac_in = build_aac_type(track)?;
                writer.SetInputMediaType(idx, &aac_in, None)?;
                audio_indices.push(idx);
                audio_rates.push(track.sample_rate);
            }

            writer.BeginWriting()?;

            Ok(Self {
                writer: Some(writer),
                path: path.as_ref().to_path_buf(),
                stream_index,
                audio_indices,
                audio_rates,
                fps: cfg.fps,
                finalized: false,
            })
        }
    }

    pub fn write_audio(&mut self, track: usize, data: &[u8], timestamp: Duration) -> Result<()> {
        let idx = *self
            .audio_indices
            .get(track)
            .ok_or_else(|| RecorderError::Audio(format!("no audio track {track}")))?;
        unsafe {
            let buffer = MFCreateMemoryBuffer(data.len() as u32)?;
            let mut ptr: *mut u8 = std::ptr::null_mut();
            buffer.Lock(&mut ptr, None, None)?;
            std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
            buffer.Unlock()?;
            buffer.SetCurrentLength(data.len() as u32)?;

            let sample = MFCreateSample()?;
            sample.AddBuffer(&buffer)?;
            sample.SetSampleTime(duration_to_hns(timestamp))?;
            let rate = self.audio_rates.get(track).copied().unwrap_or(48000).max(1);
            sample.SetSampleDuration(1024 * HNS_PER_SEC / rate as i64)?;
            if let Some(writer) = self.writer.as_ref() {
                writer.WriteSample(idx, &sample)?;
            }
        }
        Ok(())
    }

    pub fn write(&mut self, sample: &EncodedSample) -> Result<()> {
        unsafe {
            let mf_sample = self.build_sample(sample)?;
            if let Some(writer) = self.writer.as_ref() {
                writer.WriteSample(self.stream_index, &mf_sample)?;
            }
        }
        Ok(())
    }

    pub fn finalize(&mut self) -> Result<()> {
        if self.finalized {
            return Ok(());
        }
        if let Some(writer) = self.writer.take() {
            unsafe {
                writer.Finalize()?;
            }
        }
        let _ = patch_color_box(&self.path);
        self.finalized = true;
        Ok(())
    }

    unsafe fn build_sample(&self, s: &EncodedSample) -> Result<IMFSample> {
        let buffer = MFCreateMemoryBuffer(s.data.len() as u32)?;
        let mut ptr: *mut u8 = std::ptr::null_mut();
        buffer.Lock(&mut ptr, None, None)?;
        std::ptr::copy_nonoverlapping(s.data.as_ptr(), ptr, s.data.len());
        buffer.Unlock()?;
        buffer.SetCurrentLength(s.data.len() as u32)?;

        let sample = MFCreateSample()?;
        sample.AddBuffer(&buffer)?;
        sample.SetSampleTime(duration_to_hns(s.timestamp))?;
        sample.SetSampleDuration(HNS_PER_SEC / self.fps.max(1) as i64)?;
        if s.is_keyframe {
            sample.SetUINT32(&MFSampleExtension_CleanPoint, 1)?;
        }
        Ok(sample)
    }
}

impl Drop for Mp4Recorder {
    fn drop(&mut self) {
        let _ = self.finalize();
    }
}

fn duration_to_hns(d: Duration) -> i64 {
    (d.as_nanos() as i64) / 100
}

unsafe fn create_mp4_attributes() -> Result<IMFAttributes> {
    let mut attrs: Option<IMFAttributes> = None;
    MFCreateAttributes(&mut attrs, 1)?;
    let attrs = attrs.ok_or(RecorderError::NoEncoderFound)?;
    attrs.SetGUID(
        &MF_TRANSCODE_CONTAINERTYPE,
        &MFTranscodeContainerType_MPEG4,
    )?;
    Ok(attrs)
}

unsafe fn build_h264_type(cfg: &VideoConfig, params: &ParameterSets) -> Result<IMFMediaType> {
    let mt = MFCreateMediaType()?;
    mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
    mt.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)?;
    mt.SetUINT32(&MF_MT_AVG_BITRATE, cfg.bitrate)?;
    mt.SetUINT64(
        &MF_MT_FRAME_SIZE,
        ((cfg.width as u64) << 32) | cfg.height as u64,
    )?;
    mt.SetUINT64(&MF_MT_FRAME_RATE, ((cfg.fps as u64) << 32) | 1)?;
    mt.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1u64 << 32) | 1)?;
    mt.SetUINT32(
        &MF_MT_INTERLACE_MODE,
        MFVideoInterlace_Progressive.0 as u32,
    )?;
    let _ = mt.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32);
    let _ = mt.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32);
    let _ = mt.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32);
    let _ = mt.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32);
    if !params.sps.is_empty() && !params.pps.is_empty() {
        let seq_header = build_avcc(&params.sps, &params.pps);
        mt.SetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &seq_header)
            .map_err(|e| RecorderError::TypeNegotiation(format!("seq header: {e}")))?;
    }
    Ok(mt)
}

unsafe fn build_aac_type(track: &AudioTrack) -> Result<IMFMediaType> {
    let mt = MFCreateMediaType()?;
    mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
    mt.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC)?;
    mt.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
    mt.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, track.sample_rate)?;
    mt.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, track.channels as u32)?;
    mt.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, track.bitrate / 8)?;
    mt.SetUINT32(&MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION, 0x29)?;
    let mut user_data = vec![0u8; 12];
    user_data.extend_from_slice(&track.asc);
    mt.SetBlob(&MF_MT_USER_DATA, &user_data)?;
    Ok(mt)
}

pub fn build_avcc(sps: &[u8], pps: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(11 + sps.len() + pps.len());
    v.push(1);
    v.push(sps.get(1).copied().unwrap_or(0x64));
    v.push(sps.get(2).copied().unwrap_or(0));
    v.push(sps.get(3).copied().unwrap_or(0x1f));
    v.push(0xff);
    v.push(0xe1);
    v.extend_from_slice(&(sps.len() as u16).to_be_bytes());
    v.extend_from_slice(sps);
    v.push(1);
    v.extend_from_slice(&(pps.len() as u16).to_be_bytes());
    v.extend_from_slice(pps);
    v
}

#[derive(Clone, Copy)]
struct BoxRef {
    start: usize,
    size: usize,
}

fn read_box(data: &[u8], pos: usize, end: usize) -> Option<(BoxRef, [u8; 4])> {
    if pos + 8 > end {
        return None;
    }
    let mut size = u32::from_be_bytes(data[pos..pos + 4].try_into().ok()?) as usize;
    let mut header = 8usize;
    if size == 1 {
        if pos + 16 > end {
            return None;
        }
        size = u64::from_be_bytes(data[pos + 8..pos + 16].try_into().ok()?) as usize;
        header = 16;
    } else if size == 0 {
        size = end - pos;
    }
    if size < header || pos + size > end {
        return None;
    }
    let kind: [u8; 4] = data[pos + 4..pos + 8].try_into().ok()?;
    Some((BoxRef { start: pos, size }, kind))
}

fn container_header(kind: &[u8; 4]) -> Option<usize> {
    match kind {
        b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" => Some(8),
        b"stsd" => Some(16),
        b"avc1" => Some(86),
        _ => None,
    }
}

fn find_path(
    data: &[u8],
    start: usize,
    end: usize,
    target: &[u8; 4],
    path: &mut Vec<BoxRef>,
    found: &mut Option<Vec<BoxRef>>,
) {
    let mut pos = start;
    while let Some((box_ref, kind)) = read_box(data, pos, end) {
        path.push(box_ref);
        if &kind == target {
            *found = Some(path.clone());
            return;
        }
        if let Some(header) = container_header(&kind) {
            let child_start = box_ref.start + header;
            find_path(data, child_start, box_ref.start + box_ref.size, target, path, found);
            if found.is_some() {
                return;
            }
        }
        path.pop();
        pos = box_ref.start + box_ref.size;
    }
}

fn patch_color_box(path: &Path) -> std::io::Result<()> {
    let data = std::fs::read(path)?;
    let mut current = Vec::new();
    let mut found = None;
    find_path(&data, 0, data.len(), b"avc1", &mut current, &mut found);
    let Some(path_boxes) = found else {
        return Ok(());
    };
    let Some(avc1) = path_boxes.last().copied() else {
        return Ok(());
    };
    let insert_at = avc1.start + avc1.size;
    let colr: [u8; 19] = [
        0, 0, 0, 19, b'c', b'o', b'l', b'r', b'n', b'c', b'l', b'x', 0, 1, 0, 1, 0, 1, 0,
    ];
    let mut patched = data;
    patched.splice(insert_at..insert_at, colr.iter().copied());
    for box_ref in &path_boxes {
        let start = box_ref.start;
        if start + 8 > patched.len() {
            continue;
        }
        let current_size = u32::from_be_bytes(patched[start..start + 4].try_into().unwrap());
        if current_size == 1 {
            continue;
        }
        let new_size = current_size.saturating_add(colr.len() as u32);
        patched[start..start + 4].copy_from_slice(&new_size.to_be_bytes());
    }
    std::fs::write(path, patched)
}

fn to_wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}
