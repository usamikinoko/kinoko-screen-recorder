use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender};
use std::sync::Arc;
use std::time::Duration;

use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
};

use super::{AudioBuffer, AudioSource};
use crate::recorder::Result;

pub const SAMPLE_RATE: u32 = 48_000;
pub const CHANNELS: u16 = 2;

pub struct AudioCapture {
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Drop for AudioCapture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

pub fn start(source: AudioSource, bound: usize) -> Result<(AudioCapture, Receiver<AudioBuffer>)> {
    let (tx, rx) = std::sync::mpsc::sync_channel::<AudioBuffer>(bound);
    let stop = Arc::new(AtomicBool::new(false));
    let stop_thread = stop.clone();
    let handle = std::thread::spawn(move || {
        let _ = capture_loop(source, tx, stop_thread);
    });
    Ok((
        AudioCapture {
            stop,
            handle: Some(handle),
        },
        rx,
    ))
}

unsafe fn activate_client(source: AudioSource) -> Result<IAudioClient> {
    let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let flow = match source {
        AudioSource::SystemLoopback => eRender,
        AudioSource::Microphone => eCapture,
    };
    let device = enumerator.GetDefaultAudioEndpoint(flow, eConsole)?;
    let client = device.Activate::<IAudioClient>(CLSCTX_ALL, None)?;
    Ok(client)
}

fn capture_loop(
    source: AudioSource,
    tx: SyncSender<AudioBuffer>,
    stop: Arc<AtomicBool>,
) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let client = activate_client(source)?;
        let fmt_ptr = client.GetMixFormat()?;
        let fmt = *fmt_ptr;
        let sample_rate = fmt.nSamplesPerSec;
        let channels = fmt.nChannels;
        let is_float = format_is_float(fmt_ptr);
        let bits = fmt.wBitsPerSample;

        let stream_flags = match source {
            AudioSource::SystemLoopback => AUDCLNT_STREAMFLAGS_LOOPBACK,
            AudioSource::Microphone => 0,
        };
        client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            stream_flags,
            2_000_000,
            0,
            fmt_ptr,
            None,
        )?;

        let capture: IAudioCaptureClient = client.GetService()?;
        client.Start()?;
        CoTaskMemFree(Some(fmt_ptr as *const _));

        let mut resampler = StereoResampler::new(sample_rate);

        while !stop.load(Ordering::SeqCst) {
            let packet_len = capture.GetNextPacketSize()?;
            if packet_len == 0 {
                std::thread::sleep(Duration::from_millis(10));
                continue;
            }

            let mut data_ptr: *mut u8 = std::ptr::null_mut();
            let mut num_frames: u32 = 0;
            let mut flags: u32 = 0;
            capture.GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)?;

            let silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0;
            let frame_bytes = (bits / 8) as usize * channels as usize;
            let byte_len = num_frames as usize * frame_bytes;
            let pcm16 = if silent {
                vec![0u8; num_frames as usize * 2 * channels as usize]
            } else {
                let raw = std::slice::from_raw_parts(data_ptr, byte_len);
                to_pcm16(raw, is_float, bits)
            };
            capture.ReleaseBuffer(num_frames)?;

            let stereo = resampler.process(&pcm16, channels);
            if stereo.is_empty() {
                continue;
            }
            let _ = tx.try_send(AudioBuffer { data: stereo });
        }

        client.Stop()?;
        Ok(())
    }
}

unsafe fn format_is_float(fmt: *const WAVEFORMATEX) -> bool {
    const WAVE_FORMAT_IEEE_FLOAT: u16 = 0x0003;
    const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;
    match (*fmt).wFormatTag {
        WAVE_FORMAT_IEEE_FLOAT => true,
        WAVE_FORMAT_EXTENSIBLE => {
            use windows::Win32::Media::Multimedia::KSDATAFORMAT_SUBTYPE_IEEE_FLOAT;
            let ext = fmt as *const WAVEFORMATEXTENSIBLE;
            let subformat = std::ptr::addr_of!((*ext).SubFormat).read_unaligned();
            subformat == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT
        }
        _ => false,
    }
}

fn to_pcm16(raw: &[u8], is_float: bool, bits: u16) -> Vec<u8> {
    if is_float && bits == 32 {
        let n = raw.len() / 4;
        let mut out = Vec::with_capacity(n * 2);
        for i in 0..n {
            let f = f32::from_le_bytes([
                raw[i * 4],
                raw[i * 4 + 1],
                raw[i * 4 + 2],
                raw[i * 4 + 3],
            ]);
            let s = (f.clamp(-1.0, 1.0) * 32767.0) as i16;
            out.extend_from_slice(&s.to_le_bytes());
        }
        out
    } else if bits == 16 {
        raw.to_vec()
    } else if bits == 32 {
        let n = raw.len() / 4;
        let mut out = Vec::with_capacity(n * 2);
        for i in 0..n {
            out.push(raw[i * 4 + 2]);
            out.push(raw[i * 4 + 3]);
        }
        out
    } else {
        raw.to_vec()
    }
}

struct StereoResampler {
    step: f64,
    pos: f64,
    prev: (i16, i16),
}

impl StereoResampler {
    fn new(input_rate: u32) -> Self {
        Self {
            step: input_rate as f64 / SAMPLE_RATE as f64,
            pos: 0.0,
            prev: (0, 0),
        }
    }

    fn process(&mut self, pcm16: &[u8], channels: u16) -> Vec<u8> {
        let ch = channels.max(1) as usize;
        let frames = pcm16.len() / (2 * ch);
        if frames == 0 {
            return Vec::new();
        }
        let mut stereo = Vec::with_capacity(frames * 4);
        for i in 0..frames {
            let base = i * ch * 2;
            let left = i16::from_le_bytes([pcm16[base], pcm16[base + 1]]);
            let right = if ch > 1 {
                i16::from_le_bytes([pcm16[base + 2], pcm16[base + 3]])
            } else {
                left
            };
            stereo.push(left);
            stereo.push(right);
        }

        if (self.step - 1.0).abs() < f64::EPSILON {
            self.prev = (stereo[stereo.len() - 2], stereo[stereo.len() - 1]);
            return stereo.iter().flat_map(|s| s.to_le_bytes()).collect();
        }

        let mut out = Vec::new();
        let mut pos = self.pos;
        while pos < frames as f64 {
            let i = pos.floor() as isize;
            let frac = pos - i as f64;
            let a = if i < 0 {
                self.prev
            } else {
                let idx = i as usize;
                (stereo[idx * 2], stereo[idx * 2 + 1])
            };
            let b = if i + 1 >= frames as isize {
                (stereo[(frames - 1) * 2], stereo[(frames - 1) * 2 + 1])
            } else {
                let idx = (i + 1) as usize;
                (stereo[idx * 2], stereo[idx * 2 + 1])
            };
            let l = (a.0 as f64 + (b.0 as f64 - a.0 as f64) * frac).round() as i16;
            let r = (a.1 as f64 + (b.1 as f64 - a.1 as f64) * frac).round() as i16;
            out.extend_from_slice(&l.to_le_bytes());
            out.extend_from_slice(&r.to_le_bytes());
            pos += self.step;
        }
        self.pos = pos - frames as f64;
        self.prev = (stereo[stereo.len() - 2], stereo[stereo.len() - 1]);
        out
    }
}

