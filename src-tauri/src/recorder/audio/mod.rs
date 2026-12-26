pub mod aac;
pub mod capture;

use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioSource {
    SystemLoopback,
    Microphone,
}

#[derive(Clone)]
pub struct EncodedAudio {
    pub data: Vec<u8>,
    pub timestamp: Duration,
}

pub struct AudioBuffer {
    pub data: Vec<u8>,
}
