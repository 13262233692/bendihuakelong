pub mod ai_engine;
pub mod audio_streamer;
pub mod profile_manager;
pub mod ring_buffer;
pub mod virtual_output;

pub use profile_manager::{BlendRequest, BlendResult, InterpolationMethod, Preset};

use std::sync::Arc;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceProfile {
    pub pitch_shift: f32,
    pub formant_shift: f32,
    pub harmony: f32,
    pub roughness: f32,
    pub speed: f32,
    pub volume: f32,
    pub echo: f32,
    pub reverb: f32,
}

impl Default for VoiceProfile {
    fn default() -> Self {
        Self {
            pitch_shift: 0.0,
            formant_shift: 0.0,
            harmony: 0.0,
            roughness: 0.0,
            speed: 1.0,
            volume: 1.0,
            echo: 0.0,
            reverb: 0.0,
        }
    }
}

impl VoiceProfile {
    pub fn to_vec(&self) -> Vec<f32> {
        vec![
            self.pitch_shift,
            self.formant_shift,
            self.harmony,
            self.roughness,
            self.speed,
            self.volume,
            self.echo,
            self.reverb,
        ]
    }

    pub fn from_vec(v: &[f32]) -> Self {
        Self {
            pitch_shift: v.get(0).copied().unwrap_or(0.0),
            formant_shift: v.get(1).copied().unwrap_or(0.0),
            harmony: v.get(2).copied().unwrap_or(0.0),
            roughness: v.get(3).copied().unwrap_or(0.0),
            speed: v.get(4).copied().unwrap_or(1.0),
            volume: v.get(5).copied().unwrap_or(1.0),
            echo: v.get(6).copied().unwrap_or(0.0),
            reverb: v.get(7).copied().unwrap_or(0.0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamStatus {
    pub is_running: bool,
    pub input_device: Option<String>,
    pub output_device: Option<String>,
    pub sample_rate: u32,
    pub latency_ms: f64,
    pub buffer_utilization: f32,
    pub buffer_available: usize,
    pub underrun_count: u64,
    pub xruns: u64,
}

pub struct AppState {
    pub voice_profile: RwLock<VoiceProfile>,
    pub stream_status: RwLock<StreamStatus>,
    pub is_streaming: RwLock<bool>,
}

impl AppState {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            voice_profile: RwLock::new(VoiceProfile::default()),
            stream_status: RwLock::new(StreamStatus {
                is_running: false,
                input_device: None,
                output_device: None,
                sample_rate: 48000,
                latency_ms: 20.0,
                buffer_utilization: 0.0,
                buffer_available: 0,
                underrun_count: 0,
                xruns: 0,
            }),
            is_streaming: RwLock::new(false),
        })
    }
}
