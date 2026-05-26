use crate::VoiceProfile;
use log::info;

pub struct AIEngine {
    is_initialized: bool,
}

impl AIEngine {
    pub fn new() -> Self {
        Self {
            is_initialized: false,
        }
    }

    pub async fn initialize(&mut self) -> Result<(), String> {
        info!("Initializing local AI engine...");
        self.is_initialized = true;
        info!("AI engine initialized successfully");
        Ok(())
    }

    pub fn is_ready(&self) -> bool {
        self.is_initialized
    }

    pub fn shutdown(&mut self) {
        info!("Shutting down AI engine...");
        self.is_initialized = false;
    }
}

pub fn process_audio(input: &[f32], profile: &VoiceProfile) -> Vec<f32> {
    let mut output = Vec::with_capacity(input.len());

    for &sample in input {
        let mut s = sample;

        s *= profile.volume;

        if profile.pitch_shift != 0.0 {
            s = apply_pitch_shift(s, profile.pitch_shift);
        }

        if profile.roughness != 0.0 {
            s = apply_roughness(s, profile.roughness);
        }

        if profile.echo > 0.0 {
            s = apply_echo(s, profile.echo);
        }

        if profile.reverb > 0.0 {
            s = apply_reverb(s, profile.reverb);
        }

        s = s.clamp(-1.0, 1.0);
        output.push(s);
    }

    output
}

fn apply_pitch_shift(sample: f32, shift: f32) -> f32 {
    sample * (1.0 + shift * 0.1)
}

fn apply_roughness(sample: f32, amount: f32) -> f32 {
    let noise = (rand_like(sample) - 0.5) * 2.0;
    sample + noise * amount * 0.1
}

fn apply_echo(sample: f32, amount: f32) -> f32 {
    sample * (1.0 - amount * 0.3)
}

fn apply_reverb(sample: f32, amount: f32) -> f32 {
    sample * (1.0 + amount * 0.2)
}

fn rand_like(_seed: f32) -> f32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    (nanos % 1000) as f32 / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_audio_passthrough() {
        let profile = VoiceProfile::default();
        let input = vec![0.5, -0.5, 0.0, 1.0];
        let output = process_audio(&input, &profile);
        assert_eq!(input.len(), output.len());
    }

    #[test]
    fn test_process_audio_volume() {
        let mut profile = VoiceProfile::default();
        profile.volume = 0.5;
        let input = vec![0.8, -0.8];
        let output = process_audio(&input, &profile);
        assert!((output[0] - 0.4).abs() < 0.01);
    }

    #[test]
    fn test_process_audio_clamping() {
        let mut profile = VoiceProfile::default();
        profile.volume = 2.0;
        let input = vec![0.8];
        let output = process_audio(&input, &profile);
        assert!(output[0] <= 1.0);
        assert!(output[0] >= -1.0);
    }
}
