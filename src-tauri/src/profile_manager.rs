use crate::VoiceProfile;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub profile: VoiceProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InterpolationMethod {
    Linear,
    Slerp,
    EaseInOut,
    Spring,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlendRequest {
    pub preset_a_id: String,
    pub preset_b_id: String,
    pub weight: f32,
    pub method: InterpolationMethod,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlendResult {
    pub blended: VoiceProfile,
    pub weight: f32,
    pub method: InterpolationMethod,
}

pub struct ProfileManager {
    presets: Vec<Preset>,
}

impl ProfileManager {
    pub fn new() -> Self {
        Self {
            presets: Self::default_presets(),
        }
    }

    fn default_presets() -> Vec<Preset> {
        vec![
            Preset {
                id: "original".to_string(),
                name: "🎤 原声".to_string(),
                description: "原始声音，无任何处理".to_string(),
                profile: VoiceProfile {
                    pitch_shift: 0.0,
                    formant_shift: 0.0,
                    harmony: 0.0,
                    roughness: 0.0,
                    speed: 1.0,
                    volume: 1.0,
                    echo: 0.0,
                    reverb: 0.0,
                },
            },
            Preset {
                id: "deep".to_string(),
                name: "🔊 低沉".to_string(),
                description: "深沉浑厚的低音效果".to_string(),
                profile: VoiceProfile {
                    pitch_shift: -5.0,
                    formant_shift: -3.0,
                    harmony: 0.0,
                    roughness: 0.2,
                    speed: 0.95,
                    volume: 1.1,
                    echo: 0.05,
                    reverb: 0.1,
                },
            },
            Preset {
                id: "high".to_string(),
                name: "🎵 高亢".to_string(),
                description: "明亮清脆的高音效果".to_string(),
                profile: VoiceProfile {
                    pitch_shift: 5.0,
                    formant_shift: 3.0,
                    harmony: 0.1,
                    roughness: 0.0,
                    speed: 1.05,
                    volume: 1.0,
                    echo: 0.0,
                    reverb: 0.05,
                },
            },
            Preset {
                id: "warm".to_string(),
                name: "🔥 温暖".to_string(),
                description: "温暖柔和的音色".to_string(),
                profile: VoiceProfile {
                    pitch_shift: -2.0,
                    formant_shift: -1.0,
                    harmony: 0.15,
                    roughness: 0.05,
                    speed: 1.0,
                    volume: 1.05,
                    echo: 0.0,
                    reverb: 0.2,
                },
            },
            Preset {
                id: "bright".to_string(),
                name: "💡 明亮".to_string(),
                description: "清晰明亮的人声".to_string(),
                profile: VoiceProfile {
                    pitch_shift: 2.0,
                    formant_shift: 2.0,
                    harmony: 0.05,
                    roughness: 0.0,
                    speed: 1.02,
                    volume: 1.0,
                    echo: 0.0,
                    reverb: 0.08,
                },
            },
            Preset {
                id: "robot".to_string(),
                name: "🤖 机械".to_string(),
                description: "机器人般的电子音色".to_string(),
                profile: VoiceProfile {
                    pitch_shift: 0.0,
                    formant_shift: -8.0,
                    harmony: 0.3,
                    roughness: 0.8,
                    speed: 1.0,
                    volume: 1.0,
                    echo: 0.2,
                    reverb: 0.1,
                },
            },
            Preset {
                id: "demon".to_string(),
                name: "👿 恶魔".to_string(),
                description: "恐怖的恶魔声线".to_string(),
                profile: VoiceProfile {
                    pitch_shift: -10.0,
                    formant_shift: -5.0,
                    harmony: 0.0,
                    roughness: 0.9,
                    speed: 0.9,
                    volume: 1.2,
                    echo: 0.15,
                    reverb: 0.3,
                },
            },
            Preset {
                id: "chipmunk".to_string(),
                name: "🐿️ 花栗鼠".to_string(),
                description: "快速高音的可爱音色".to_string(),
                profile: VoiceProfile {
                    pitch_shift: 10.0,
                    formant_shift: 5.0,
                    harmony: 0.0,
                    roughness: 0.0,
                    speed: 1.2,
                    volume: 1.0,
                    echo: 0.0,
                    reverb: 0.0,
                },
            },
            Preset {
                id: "whisper".to_string(),
                name: "💨 耳语".to_string(),
                description: "轻柔的耳语效果".to_string(),
                profile: VoiceProfile {
                    pitch_shift: -1.0,
                    formant_shift: 0.0,
                    harmony: 0.0,
                    roughness: 0.4,
                    speed: 0.95,
                    volume: 0.5,
                    echo: 0.0,
                    reverb: 0.15,
                },
            },
            Preset {
                id: "echo_cave".to_string(),
                name: "🏔️ 山洞".to_string(),
                description: "山洞回声效果".to_string(),
                profile: VoiceProfile {
                    pitch_shift: 0.0,
                    formant_shift: 0.0,
                    harmony: 0.0,
                    roughness: 0.0,
                    speed: 0.98,
                    volume: 1.0,
                    echo: 0.4,
                    reverb: 0.5,
                },
            },
            Preset {
                id: "radio".to_string(),
                name: "📻 电台".to_string(),
                description: "老式电台的音色".to_string(),
                profile: VoiceProfile {
                    pitch_shift: 0.0,
                    formant_shift: -2.0,
                    harmony: 0.0,
                    roughness: 0.6,
                    speed: 1.0,
                    volume: 0.9,
                    echo: 0.0,
                    reverb: 0.05,
                },
            },
            Preset {
                id: "soulful".to_string(),
                name: "🎶 灵魂".to_string(),
                description: "富有感情的灵魂唱腔".to_string(),
                profile: VoiceProfile {
                    pitch_shift: -1.0,
                    formant_shift: -0.5,
                    harmony: 0.2,
                    roughness: 0.1,
                    speed: 0.95,
                    volume: 1.05,
                    echo: 0.05,
                    reverb: 0.25,
                },
            },
        ]
    }

    pub fn list_presets(&self) -> Vec<Preset> {
        self.presets.clone()
    }

    pub fn get_preset(&self, id: &str) -> Option<Preset> {
        self.presets.iter().find(|p| p.id == id).cloned()
    }

    pub fn add_preset(&mut self, preset: Preset) {
        if let Some(pos) = self.presets.iter().position(|p| p.id == preset.id) {
            self.presets[pos] = preset;
        } else {
            self.presets.push(preset);
        }
    }

    pub fn remove_preset(&mut self, id: &str) -> bool {
        if let Some(pos) = self.presets.iter().position(|p| p.id == id) {
            self.presets.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn blend(&self, request: &BlendRequest) -> Result<BlendResult, String> {
        let preset_a = self
            .get_preset(&request.preset_a_id)
            .ok_or_else(|| format!("Preset A not found: {}", request.preset_a_id))?;
        let preset_b = self
            .get_preset(&request.preset_b_id)
            .ok_or_else(|| format!("Preset B not found: {}", request.preset_b_id))?;

        let weight = request.weight.clamp(0.0, 1.0);

        let blended = match request.method {
            InterpolationMethod::Linear => {
                Self::lerp(&preset_a.profile, &preset_b.profile, weight)
            }
            InterpolationMethod::Slerp => {
                Self::slerp(&preset_a.profile, &preset_b.profile, weight)
            }
            InterpolationMethod::EaseInOut => {
                let eased = ease_in_out_cubic(weight);
                Self::lerp(&preset_a.profile, &preset_b.profile, eased)
            }
            InterpolationMethod::Spring => {
                let spr = spring_ease(weight);
                Self::lerp(&preset_a.profile, &preset_b.profile, spr)
            }
        };

        Ok(BlendResult {
            blended,
            weight,
            method: request.method.clone(),
        })
    }

    pub fn blend_custom(
        &self,
        profile_a: &VoiceProfile,
        profile_b: &VoiceProfile,
        weight: f32,
        method: InterpolationMethod,
    ) -> VoiceProfile {
        let w = weight.clamp(0.0, 1.0);
        match method {
            InterpolationMethod::Linear => Self::lerp(profile_a, profile_b, w),
            InterpolationMethod::Slerp => Self::slerp(profile_a, profile_b, w),
            InterpolationMethod::EaseInOut => {
                let eased = ease_in_out_cubic(w);
                Self::lerp(profile_a, profile_b, eased)
            }
            InterpolationMethod::Spring => {
                let spr = spring_ease(w);
                Self::lerp(profile_a, profile_b, spr)
            }
        }
    }

    fn lerp(a: &VoiceProfile, b: &VoiceProfile, t: f32) -> VoiceProfile {
        VoiceProfile {
            pitch_shift: lerp_f32(a.pitch_shift, b.pitch_shift, t),
            formant_shift: lerp_f32(a.formant_shift, b.formant_shift, t),
            harmony: lerp_f32(a.harmony, b.harmony, t),
            roughness: lerp_f32(a.roughness, b.roughness, t),
            speed: lerp_f32(a.speed, b.speed, t),
            volume: lerp_f32(a.volume, b.volume, t),
            echo: lerp_f32(a.echo, b.echo, t),
            reverb: lerp_f32(a.reverb, b.reverb, t),
        }
    }

    fn slerp(a: &VoiceProfile, b: &VoiceProfile, t: f32) -> VoiceProfile {
        let vec_a = profile_to_vec(a);
        let vec_b = profile_to_vec(b);

        let mag_a = magnitude(&vec_a);
        let mag_b = magnitude(&vec_b);

        if mag_a < 1e-6 || mag_b < 1e-6 {
            return Self::lerp(a, b, t);
        }

        let norm_a: Vec<f32> = vec_a.iter().map(|&x| x / mag_a).collect();
        let norm_b: Vec<f32> = vec_b.iter().map(|&x| x / mag_b).collect();

        let dot = dot_product(&norm_a, &norm_b).clamp(-1.0, 1.0);
        let omega = dot.acos();

        if omega.abs() < 1e-6 {
            return Self::lerp(a, b, t);
        }

        let sin_omega = omega.sin();
        let s1 = ((1.0 - t) * omega).sin() / sin_omega;
        let s2 = (t * omega).sin() / sin_omega;

        let slerp_vec: Vec<f32> = norm_a
            .iter()
            .zip(norm_b.iter())
            .map(|(&a, &b)| s1 * a + s2 * b)
            .collect();

        let mag_result = lerp_f32(mag_a, mag_b, t);
        let result_vec: Vec<f32> = slerp_vec.iter().map(|&x| x * mag_result).collect();

        vec_to_profile(&result_vec)
    }

    pub fn morph_path(
        &self,
        preset_a_id: &str,
        preset_b_id: &str,
        steps: usize,
        method: InterpolationMethod,
    ) -> Result<Vec<VoiceProfile>, String> {
        let preset_a = self
            .get_preset(preset_a_id)
            .ok_or_else(|| format!("Preset A not found: {}", preset_a_id))?;
        let preset_b = self
            .get_preset(preset_b_id)
            .ok_or_else(|| format!("Preset B not found: {}", preset_b_id))?;

        let mut path = Vec::with_capacity(steps);
        for i in 0..steps {
            let t = if steps == 1 {
                0.0
            } else {
                i as f32 / (steps - 1) as f32
            };
            let blended = self.blend_custom(&preset_a.profile, &preset_b.profile, t, method.clone());
            path.push(blended);
        }

        Ok(path)
    }
}

impl Default for ProfileManager {
    fn default() -> Self {
        Self::new()
    }
}

fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn ease_in_out_cubic(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

fn spring_ease(t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }

    let wobble = (t * 8.0 * std::f32::consts::PI).sin();
    let envelope = 1.0 - (1.0 - t).powi(2);

    t + wobble * 0.1 * envelope
}

fn profile_to_vec(p: &VoiceProfile) -> Vec<f32> {
    vec![
        p.pitch_shift,
        p.formant_shift,
        p.harmony,
        p.roughness,
        p.speed,
        p.volume,
        p.echo,
        p.reverb,
    ]
}

fn vec_to_profile(v: &[f32]) -> VoiceProfile {
    VoiceProfile {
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

fn magnitude(v: &[f32]) -> f32 {
    v.iter().map(|&x| x * x).sum::<f32>().sqrt()
}

fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lerp_at_zero() {
        let manager = ProfileManager::new();
        let result = manager.blend_custom(
            &VoiceProfile { pitch_shift: 0.0, ..Default::default() },
            &VoiceProfile { pitch_shift: 10.0, ..Default::default() },
            0.0,
            InterpolationMethod::Linear,
        );
        assert!((result.pitch_shift - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_lerp_at_one() {
        let manager = ProfileManager::new();
        let result = manager.blend_custom(
            &VoiceProfile { pitch_shift: 0.0, ..Default::default() },
            &VoiceProfile { pitch_shift: 10.0, ..Default::default() },
            1.0,
            InterpolationMethod::Linear,
        );
        assert!((result.pitch_shift - 10.0).abs() < 0.001);
    }

    #[test]
    fn test_lerp_at_half() {
        let manager = ProfileManager::new();
        let result = manager.blend_custom(
            &VoiceProfile { pitch_shift: 0.0, ..Default::default() },
            &VoiceProfile { pitch_shift: 10.0, ..Default::default() },
            0.5,
            InterpolationMethod::Linear,
        );
        assert!((result.pitch_shift - 5.0).abs() < 0.001);
    }

    #[test]
    fn test_ease_in_out_cubic() {
        assert!((ease_in_out_cubic(0.0) - 0.0).abs() < 0.001);
        assert!((ease_in_out_cubic(0.5) - 0.5).abs() < 0.001);
        assert!((ease_in_out_cubic(1.0) - 1.0).abs() < 0.001);
        assert!(ease_in_out_cubic(0.25) < 0.25);
        assert!(ease_in_out_cubic(0.75) > 0.75);
    }

    #[test]
    fn test_spring_ease_bounds() {
        assert!((spring_ease(0.0) - 0.0).abs() < 0.001);
        assert!((spring_ease(1.0) - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_list_presets() {
        let manager = ProfileManager::new();
        let presets = manager.list_presets();
        assert!(presets.len() >= 4);
    }

    #[test]
    fn test_get_preset() {
        let manager = ProfileManager::new();
        let preset = manager.get_preset("original");
        assert!(preset.is_some());
        assert_eq!(preset.unwrap().id, "original");
    }

    #[test]
    fn test_morph_path() {
        let manager = ProfileManager::new();
        let path = manager.morph_path("original", "deep", 5, InterpolationMethod::Linear);
        assert!(path.is_ok());
        assert_eq!(path.unwrap().len(), 5);
    }

    #[test]
    fn test_blend_valid_presets() {
        let manager = ProfileManager::new();
        let request = BlendRequest {
            preset_a_id: "original".to_string(),
            preset_b_id: "deep".to_string(),
            weight: 0.5,
            method: InterpolationMethod::Linear,
        };
        let result = manager.blend(&request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_blend_invalid_preset() {
        let manager = ProfileManager::new();
        let request = BlendRequest {
            preset_a_id: "nonexistent".to_string(),
            preset_b_id: "deep".to_string(),
            weight: 0.5,
            method: InterpolationMethod::Linear,
        };
        let result = manager.blend(&request);
        assert!(result.is_err());
    }

    #[test]
    fn test_vec_profile_roundtrip() {
        let profile = VoiceProfile {
            pitch_shift: 3.0,
            formant_shift: 2.0,
            harmony: 0.5,
            roughness: 0.3,
            speed: 1.1,
            volume: 0.9,
            echo: 0.2,
            reverb: 0.4,
        };
        let vec = profile_to_vec(&profile);
        let back = vec_to_profile(&vec);
        assert!((profile.pitch_shift - back.pitch_shift).abs() < 0.001);
        assert!((profile.formant_shift - back.formant_shift).abs() < 0.001);
        assert!((profile.harmony - back.harmony).abs() < 0.001);
    }
}
