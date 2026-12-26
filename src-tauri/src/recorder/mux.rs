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
    writer: IMFSinkWriter,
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
                writer,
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
            self.writer.WriteSample(idx, &sample)?;
        }
        Ok(())
    }

    pub fn write(&mut self, sample: &EncodedSample) -> Result<()> {
        unsafe {
            let mf_sample = self.build_sample(sample)?;
            self.writer.WriteSample(self.stream_index, &mf_sample)?;
        }
        Ok(())
    }

    pub fn finalize(&mut self) -> Result<()> {
        if self.finalized {
            return Ok(());
        }
        unsafe {
            self.writer.Finalize()?;
        }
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

fn to_wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}
