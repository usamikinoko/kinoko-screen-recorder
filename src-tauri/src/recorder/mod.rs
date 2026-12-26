mod audio;
mod capture;
mod convert;
mod encoder;
mod mux;

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;

use audio::aac::AacEncoder;
use audio::capture::{self as audio_capture, AudioCapture, CHANNELS, SAMPLE_RATE};
use audio::{AudioBuffer, AudioSource};
use capture::{CaptureConfig, CaptureSession};
use convert::SourceArea;
use encoder::MfH264Encoder;
use mux::{AudioTrack, Mp4Recorder};

#[derive(thiserror::Error, Debug)]
pub enum RecorderError {
    #[error("windows API error: {0}")]
    Windows(#[from] windows::core::Error),
    #[error("no monitor at index {0}")]
    MonitorNotFound(usize),
    #[error("capture is not supported on this system")]
    CaptureUnsupported,
    #[error("no H.264 encoder found")]
    NoEncoderFound,
    #[error("encoder type negotiation failed: {0}")]
    TypeNegotiation(String),
    #[error("audio error: {0}")]
    Audio(String),
    #[error("recording worker failed: {0}")]
    Worker(String),
    #[error("invalid recording area: {0}")]
    InvalidArea(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, RecorderError>;

pub struct CapturedFrame {
    pub texture: ID3D11Texture2D,
}

unsafe impl Send for CapturedFrame {}

#[derive(Clone, Copy, Debug)]
pub enum CaptureTarget {
    Monitor(usize),
    Window(isize),
}

#[derive(Clone, Copy, Debug)]
pub enum RecordMode {
    Fullscreen,
    Window(isize),
    Region { x: i32, y: i32, width: u32, height: u32 },
}

#[derive(Clone, Debug)]
pub struct VideoConfig {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bitrate: u32,
    pub quality: u32,
    pub saturation: f32,
}

#[derive(Clone, Default)]
pub struct ParameterSets {
    pub sps: Vec<u8>,
    pub pps: Vec<u8>,
}

#[derive(Clone)]
pub struct EncodedSample {
    pub data: Vec<u8>,
    pub timestamp: Duration,
    pub is_keyframe: bool,
}

#[derive(Clone)]
pub struct RecorderClock {
    inner: Arc<Mutex<ClockInner>>,
}

struct ClockInner {
    started: Instant,
    paused: bool,
    paused_at: Option<Instant>,
    paused_total: Duration,
}

impl RecorderClock {
    fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(ClockInner {
                started: Instant::now(),
                paused: false,
                paused_at: None,
                paused_total: Duration::ZERO,
            })),
        }
    }

    pub fn pause(&self) {
        if let Ok(mut g) = self.inner.lock() {
            if !g.paused {
                g.paused = true;
                g.paused_at = Some(Instant::now());
            }
        }
    }

    pub fn resume(&self) {
        if let Ok(mut g) = self.inner.lock() {
            if g.paused {
                if let Some(at) = g.paused_at.take() {
                    g.paused_total += at.elapsed();
                }
                g.paused = false;
            }
        }
    }

    pub fn is_paused(&self) -> bool {
        self.inner.lock().map(|g| g.paused).unwrap_or(false)
    }

    fn reset(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.started = Instant::now();
            g.paused = false;
            g.paused_at = None;
            g.paused_total = Duration::ZERO;
        }
    }

    pub fn elapsed(&self) -> Duration {
        let Ok(g) = self.inner.lock() else {
            return Duration::ZERO;
        };
        let now = Instant::now();
        let mut elapsed = now
            .saturating_duration_since(g.started)
            .saturating_sub(g.paused_total);
        if let Some(at) = g.paused_at {
            elapsed = elapsed.saturating_sub(now.saturating_duration_since(at));
        }
        elapsed
    }
}

pub struct StartOptions {
    pub path: PathBuf,
    pub mode: RecordMode,
    pub quality: String,
    pub fps: u32,
    pub bitrate_preset: String,
    pub saturation: f32,
    pub system_audio: bool,
    pub microphone: bool,
    pub show_cursor: bool,
}

pub struct RecordingMeta {
    pub duration_ms: u64,
    pub size: u64,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub has_audio: bool,
}

pub struct RecorderHandle {
    clock: RecorderClock,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<Result<RecordingMeta>>>,
}

impl RecorderHandle {
    pub fn pause(&self) {
        self.clock.pause();
    }

    pub fn resume(&self) {
        self.clock.resume();
    }

    pub fn is_paused(&self) -> bool {
        self.clock.is_paused()
    }

    pub fn elapsed_ms(&self) -> u64 {
        self.clock.elapsed().as_millis() as u64
    }

    pub fn stop(mut self) -> Result<RecordingMeta> {
        self.stop.store(true, Ordering::SeqCst);
        match self.worker.take() {
            Some(handle) => handle
                .join()
                .map_err(|_| RecorderError::Worker("thread panicked".into()))?,
            None => Err(RecorderError::Worker("worker missing".into())),
        }
    }
}

pub fn output_size(source_w: u32, source_h: u32, quality: &str) -> (u32, u32) {
    let (max_w, max_h) = match quality {
        "720p" => (1280.0, 720.0),
        "1080p" => (1920.0, 1080.0),
        _ => (f64::INFINITY, f64::INFINITY),
    };
    let sw = source_w.max(2) as f64;
    let sh = source_h.max(2) as f64;
    let scale = (max_w / sw).min(max_h / sh).min(1.0);
    let even = |v: f64| (((v * scale).round() as u32) & !1).max(2);
    (even(sw), even(sh))
}

pub fn bitrate_for(preset: &str, width: u32, height: u32, fps: u32) -> u32 {
    let bpp = match preset {
        "standard" => 0.07,
        "ultra" => 0.30,
        _ => 0.15,
    };
    let raw = width as f64 * height as f64 * fps as f64 * bpp;
    let clamped = raw.clamp(1_000_000.0, 120_000_000.0);
    ((clamped / 100_000.0).round() as u32) * 100_000
}

pub fn quality_level(preset: &str) -> u32 {
    match preset {
        "standard" => 55,
        "ultra" => 85,
        _ => 70,
    }
}

pub fn start(options: StartOptions) -> Result<RecorderHandle> {
    let clock = RecorderClock::new();
    let stop = Arc::new(AtomicBool::new(false));
    let worker_clock = clock.clone();
    let worker_stop = stop.clone();
    let (setup_tx, setup_rx) = std::sync::mpsc::channel::<Result<()>>();

    let worker = std::thread::spawn(move || run_worker(options, worker_clock, worker_stop, setup_tx));

    match setup_rx.recv_timeout(Duration::from_secs(15)) {
        Ok(Ok(())) => Ok(RecorderHandle {
            clock,
            stop,
            worker: Some(worker),
        }),
        Ok(Err(e)) => {
            let _ = worker.join();
            Err(e)
        }
        Err(_) => {
            stop.store(true, Ordering::SeqCst);
            let _ = worker.join();
            Err(RecorderError::Worker("setup timed out".into()))
        }
    }
}

struct Worker {
    _session: CaptureSession,
    encoder: MfH264Encoder,
    recorder: Arc<Mutex<Mp4Recorder>>,
    audio_handle: Option<JoinHandle<()>>,
    rx: Receiver<CapturedFrame>,
    last_frame: Option<ID3D11Texture2D>,
    region: Option<RecordMode>,
    fps: u32,
    warmup_slots: u64,
    clock: RecorderClock,
    stop: Arc<AtomicBool>,
    path: PathBuf,
    width: u32,
    height: u32,
    has_audio: bool,
}

fn run_worker(
    options: StartOptions,
    clock: RecorderClock,
    stop: Arc<AtomicBool>,
    setup_tx: Sender<Result<()>>,
) -> Result<RecordingMeta> {
    let worker = match setup(options, clock, stop, &setup_tx) {
        Ok(w) => w,
        Err(e) => {
            let message = e.to_string();
            let _ = setup_tx.send(Err(e));
            return Err(RecorderError::Worker(message));
        }
    };
    let _ = setup_tx.send(Ok(()));
    worker.run()
}

fn setup(
    options: StartOptions,
    clock: RecorderClock,
    stop: Arc<AtomicBool>,
    _setup_tx: &Sender<Result<()>>,
) -> Result<Worker> {
    let fps = options.fps.max(1);
    let (target, region) = match options.mode {
        RecordMode::Fullscreen => (CaptureTarget::Monitor(0), None),
        RecordMode::Window(hwnd) => (CaptureTarget::Window(hwnd), None),
        RecordMode::Region {
            x,
            y,
            width,
            height,
        } => (
            CaptureTarget::Monitor(0),
            Some((x, y, width, height)),
        ),
    };
    let (session, rx) = capture::start(
        CaptureConfig {
            target,
            capture_cursor: options.show_cursor,
        },
        2,
    )?;
    let (monitor_w, monitor_h) = session.size();
    let (source_w, source_h) = match region {
        Some((x, y, width, height)) => {
            let valid = x >= 0
                && y >= 0
                && width >= 8
                && height >= 8
                && x as u32 + width <= monitor_w
                && y as u32 + height <= monitor_h;
            if !valid {
                return Err(RecorderError::InvalidArea(
                    "选区超出屏幕范围，请重新选择".into(),
                ));
            }
            (width, height)
        }
        None => (monitor_w, monitor_h),
    };
    let (out_w, out_h) = output_size(source_w, source_h, &options.quality);
    let bitrate = bitrate_for(&options.bitrate_preset, out_w, out_h, fps);
    let video_cfg = VideoConfig {
        width: out_w,
        height: out_h,
        fps,
        bitrate,
        quality: quality_level(&options.bitrate_preset),
        saturation: options.saturation.clamp(0.6, 1.6),
    };
    let mut encoder = MfH264Encoder::new(session.device(), video_cfg.clone())?;

    let mut audio_captures: Vec<AudioCapture> = Vec::new();
    let mut audio_rxs: Vec<Receiver<AudioBuffer>> = Vec::new();
    if options.system_audio {
        if let Ok((cap, rx)) = audio_capture::start(AudioSource::SystemLoopback, 512) {
            audio_captures.push(cap);
            audio_rxs.push(rx);
        }
    }
    if options.microphone {
        if let Ok((cap, rx)) = audio_capture::start(AudioSource::Microphone, 512) {
            audio_captures.push(cap);
            audio_rxs.push(rx);
        }
    }

    clock.reset();
    let frame_ns = 1_000_000_000u64 / fps as u64;
    let mut warm_samples: Vec<EncodedSample> = Vec::new();
    let mut warm_frames: u64 = 0;
    let warm_start = Instant::now();
    let mut last_frame: Option<ID3D11Texture2D> = None;
    let region_area = region;
    while (encoder.parameter_sets().sps.is_empty() || warm_samples.is_empty())
        && warm_start.elapsed() < Duration::from_secs(6)
    {
        let deadline = warm_start + Duration::from_nanos(warm_frames * frame_ns);
        let now = Instant::now();
        if deadline > now {
            std::thread::sleep(deadline - now);
        }
        while let Ok(frame) = rx.try_recv() {
            last_frame = Some(frame.texture);
        }
        let Some(texture) = last_frame.as_ref() else {
            std::thread::sleep(Duration::from_millis(2));
            continue;
        };
        let area = area_for(texture, region_area);
        let timestamp = Duration::from_nanos(warm_frames * frame_ns);
        let mut out = Vec::new();
        encoder.encode(texture, area, timestamp, &mut out)?;
        warm_frames += 1;
        for sample in out {
            warm_samples.push(sample);
        }
        if !warm_samples.is_empty() && !encoder.parameter_sets().sps.is_empty() {
            break;
        }
    }
    if encoder.parameter_sets().sps.is_empty() || warm_samples.is_empty() {
        return Err(RecorderError::Worker("encoder warmup failed".into()));
    }

    let audio_bitrate = 192_000;
    let audio_track = if audio_rxs.is_empty() {
        None
    } else {
        match AacEncoder::new(SAMPLE_RATE, CHANNELS, audio_bitrate) {
            Ok(enc) => Some(AudioTrack {
                sample_rate: SAMPLE_RATE,
                channels: CHANNELS,
                asc: enc.audio_specific_config().to_vec(),
                bitrate: audio_bitrate,
            }),
            Err(_) => {
                audio_rxs.clear();
                audio_captures.clear();
                None
            }
        }
    };
    let has_audio = audio_track.is_some();
    let mut recorder = if let Some(track) = audio_track {
        Mp4Recorder::with_audio(&options.path, &video_cfg, encoder.parameter_sets(), &[track])?
    } else {
        Mp4Recorder::new(&options.path, &video_cfg, encoder.parameter_sets())?
    };
    for sample in &warm_samples {
        recorder.write(sample)?;
    }
    let recorder = Arc::new(Mutex::new(recorder));

    let audio_handle = if has_audio {
        let rec = recorder.clone();
        let audio_clock = clock.clone();
        let audio_stop = stop.clone();
        Some(std::thread::spawn(move || {
            if let Ok(enc) = AacEncoder::new(SAMPLE_RATE, CHANNELS, audio_bitrate) {
                let _ = audio_worker(
                    enc,
                    audio_rxs,
                    audio_captures,
                    rec,
                    audio_clock,
                    audio_stop,
                );
            }
        }))
    } else {
        None
    };

    Ok(Worker {
        _session: session,
        encoder,
        recorder,
        audio_handle,
        rx,
        last_frame,
        region: region.map(|(x, y, width, height)| RecordMode::Region {
            x,
            y,
            width,
            height,
        }),
        fps,
        warmup_slots: warm_frames,
        clock,
        stop,
        path: options.path,
        width: out_w,
        height: out_h,
        has_audio,
    })
}

fn area_for(texture: &ID3D11Texture2D, region: Option<(i32, i32, u32, u32)>) -> SourceArea {
    match region {
        Some((x, y, width, height)) => SourceArea {
            x: x as f32,
            y: y as f32,
            width: width as f32,
            height: height as f32,
        },
        None => {
            let (w, h) = texture_size(texture);
            SourceArea::full(w, h)
        }
    }
}

fn texture_size(texture: &ID3D11Texture2D) -> (u32, u32) {
    let mut desc = windows::Win32::Graphics::Direct3D11::D3D11_TEXTURE2D_DESC::default();
    unsafe { texture.GetDesc(&mut desc) };
    (desc.Width, desc.Height)
}

impl Worker {
    fn frame_area(&self, texture: &ID3D11Texture2D) -> SourceArea {
        match self.region {
            Some(RecordMode::Region {
                x,
                y,
                width,
                height,
            }) => SourceArea {
                x: x as f32,
                y: y as f32,
                width: width as f32,
                height: height as f32,
            },
            _ => {
                let (w, h) = texture_size(texture);
                SourceArea::full(w, h)
            }
        }
    }

    fn run(mut self) -> Result<RecordingMeta> {
        let loop_result = self.encode_loop();
        let mut tail = Vec::new();
        let _ = self.encoder.drain(&mut tail);
        for sample in tail {
            if let Ok(mut rec) = self.recorder.lock() {
                let _ = rec.write(&sample);
            }
        }
        if let Some(handle) = self.audio_handle.take() {
            let _ = handle.join();
        }
        let finalize_result = match self.recorder.lock() {
            Ok(mut rec) => rec.finalize(),
            Err(_) => Err(RecorderError::Worker("recorder lock poisoned".into())),
        };
        loop_result?;
        finalize_result?;
        let size = std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        let duration_ms = self.clock.elapsed().as_millis().max(1) as u64;
        Ok(RecordingMeta {
            duration_ms,
            size,
            width: self.width,
            height: self.height,
            fps: self.fps,
            has_audio: self.has_audio,
        })
    }

    fn encode_loop(&mut self) -> Result<()> {
        let fps = self.fps.max(1) as u64;
        let frame_ns = 1_000_000_000u64 / fps;
        let frame_dur = Duration::from_nanos(frame_ns);
        let slot_of = |clock: &RecorderClock| (clock.elapsed().as_nanos() as u64) / frame_ns;
        let mut next_local = 0u64;
        let mut last_local: Option<u64> = Some(self.warmup_slots.saturating_sub(1));
        let mut was_paused = false;

        while !self.stop.load(Ordering::SeqCst) {
            if self.clock.is_paused() {
                while self.rx.try_recv().is_ok() {}
                was_paused = true;
                std::thread::sleep(Duration::from_millis(10));
                continue;
            }
            if was_paused {
                next_local = slot_of(&self.clock);
                if let Some(last) = last_local {
                    next_local = next_local.max(last + 1);
                }
                was_paused = false;
            }

            let now_local = slot_of(&self.clock);
            if now_local < next_local {
                let remaining =
                    Duration::from_nanos((next_local - now_local) * frame_ns);
                std::thread::sleep(remaining.min(Duration::from_millis(4)));
                continue;
            }
            if self.stop.load(Ordering::SeqCst) {
                break;
            }
            if self.clock.is_paused() {
                continue;
            }

            while let Ok(frame) = self.rx.try_recv() {
                self.last_frame = Some(frame.texture);
            }
            let Some(texture) = self.last_frame.clone() else {
                std::thread::sleep(Duration::from_millis(2));
                continue;
            };

            let min_local = last_local.map(|l| l + 1).unwrap_or(0);
            let local = now_local.max(min_local).max(next_local);
            let timestamp = Duration::from_nanos(local * frame_ns);
            let area = self.frame_area(&texture);
            let mut out = Vec::new();
            self.encoder.encode(&texture, area, timestamp, &mut out)?;
            for sample in out {
                if let Ok(mut rec) = self.recorder.lock() {
                    rec.write(&sample)?;
                }
            }
            last_local = Some(local);
            next_local = slot_of(&self.clock).max(local + 1);
            let _ = frame_dur;
        }
        Ok(())
    }
}

fn audio_worker(
    mut encoder: AacEncoder,
    rxs: Vec<Receiver<AudioBuffer>>,
    _captures: Vec<AudioCapture>,
    recorder: Arc<Mutex<Mp4Recorder>>,
    clock: RecorderClock,
    stop: Arc<AtomicBool>,
) -> Result<()> {
    let mut queues: Vec<VecDeque<i16>> = rxs.iter().map(|_| VecDeque::new()).collect();
    let mut frames_written: u64 = 0;
    let chunk_frames: usize = 960;
    let mut encoded = Vec::new();

    loop {
        let stopping = stop.load(Ordering::SeqCst);
        if clock.is_paused() {
            for rx in &rxs {
                while rx.try_recv().is_ok() {}
            }
            for q in &mut queues {
                q.clear();
            }
            if stopping {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
            continue;
        }

        let mut got_any = false;
        for (i, rx) in rxs.iter().enumerate() {
            while let Ok(buf) = rx.try_recv() {
                got_any = true;
                queues[i].extend(
                    buf.data
                        .chunks_exact(2)
                        .map(|c| i16::from_le_bytes([c[0], c[1]])),
                );
            }
        }

        loop {
            let available = queues
                .iter()
                .map(|q| q.len() / CHANNELS as usize)
                .max()
                .unwrap_or(0);
            if available < chunk_frames {
                break;
            }
            let mut mixed = vec![0i16; chunk_frames * CHANNELS as usize];
            for q in queues.iter_mut() {
                let n = (q.len() / CHANNELS as usize).min(chunk_frames);
                for slot in mixed.iter_mut().take(n * CHANNELS as usize) {
                    let v = q.pop_front().unwrap_or(0);
                    let sum = *slot as i32 + v as i32;
                    *slot = sum.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
                }
            }
            let pcm: Vec<u8> = mixed.iter().flat_map(|s| s.to_le_bytes()).collect();
            let ts = Duration::from_nanos(frames_written * 1_000_000_000 / SAMPLE_RATE as u64);
            frames_written += chunk_frames as u64;
            encoded.clear();
            encoder.encode(&pcm, ts, &mut encoded)?;
            if let Ok(mut rec) = recorder.lock() {
                for frame in &encoded {
                    rec.write_audio(0, &frame.data, frame.timestamp)?;
                }
            }
        }

        if stopping {
            break;
        }
        if !got_any {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    encoded.clear();
    encoder.drain(&mut encoded)?;
    if let Ok(mut rec) = recorder.lock() {
        for frame in &encoded {
            rec.write_audio(0, &frame.data, frame.timestamp)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_options(name: &str, mode: RecordMode) -> StartOptions {
        let dir = std::env::temp_dir().join("kinoko-screen-test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(name);
        let _ = std::fs::remove_file(&path);
        StartOptions {
            path,
            mode,
            quality: "720p".into(),
            fps: 30,
            bitrate_preset: "standard".into(),
            saturation: 1.0,
            system_audio: false,
            microphone: false,
            show_cursor: false,
        }
    }

    #[test]
    fn records_short_clip() {
        let options = test_options("clip.mp4", RecordMode::Fullscreen);
        let path = options.path.clone();
        let handle = start(options).expect("start");
        std::thread::sleep(Duration::from_millis(600));
        handle.pause();
        std::thread::sleep(Duration::from_millis(500));
        handle.resume();
        std::thread::sleep(Duration::from_millis(900));
        let meta = handle.stop().expect("stop");
        assert!(meta.size > 1000, "size {}", meta.size);
        assert!(meta.duration_ms >= 1400, "duration {}", meta.duration_ms);
        assert!(meta.duration_ms < 2400, "duration {}", meta.duration_ms);
        assert!(path.exists());
    }
}
