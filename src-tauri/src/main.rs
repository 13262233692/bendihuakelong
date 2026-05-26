#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use bendihuakelong_lib::{
    ai_engine::AIEngine,
    audio_streamer::AudioStreamer,
    profile_manager::ProfileManager,
    virtual_output::VirtualOutput,
    AppState, BlendRequest, BlendResult, InterpolationMethod, Preset, StreamStatus, VoiceProfile,
};
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;

struct AppContext {
    streamer: Mutex<AudioStreamer>,
    ai_engine: Mutex<AIEngine>,
    virtual_output: Mutex<VirtualOutput>,
    profile_manager: Mutex<ProfileManager>,
}

#[tauri::command]
fn get_voice_profile(state: State<'_, AppState>) -> Result<VoiceProfile, String> {
    Ok(state.voice_profile.read().clone())
}

#[tauri::command]
fn update_voice_profile(state: State<'_, AppState>, profile: VoiceProfile) -> Result<(), String> {
    *state.voice_profile.write() = profile;
    Ok(())
}

#[tauri::command]
fn get_stream_status(state: State<'_, AppState>) -> Result<StreamStatus, String> {
    Ok(state.stream_status.read().clone())
}

#[tauri::command]
async fn list_input_devices(ctx: State<'_, AppContext>) -> Result<Vec<String>, String> {
    Ok(ctx.streamer.lock().await.list_input_devices())
}

#[tauri::command]
async fn list_output_devices(ctx: State<'_, AppContext>) -> Result<Vec<String>, String> {
    Ok(ctx.streamer.lock().await.list_output_devices())
}

#[tauri::command]
async fn list_virtual_devices(ctx: State<'_, AppContext>) -> Result<Vec<String>, String> {
    Ok(ctx.virtual_output.lock().await.list_devices())
}

#[tauri::command]
async fn initialize_ai_engine(ctx: State<'_, AppContext>) -> Result<(), String> {
    let mut engine = ctx.ai_engine.lock().await;
    engine.initialize().await
}

#[tauri::command]
async fn get_ai_engine_status(ctx: State<'_, AppContext>) -> Result<bool, String> {
    Ok(ctx.ai_engine.lock().await.is_ready())
}

#[tauri::command]
async fn start_stream(
    ctx: State<'_, AppContext>,
    state: State<'_, AppState>,
    input_device: Option<String>,
    output_device: Option<String>,
) -> Result<(), String> {
    let mut streamer = ctx.streamer.lock().await;
    streamer
        .start_stream(state.inner().clone(), input_device, output_device)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn stop_stream(
    ctx: State<'_, AppContext>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut streamer = ctx.streamer.lock().await;
    streamer.stop_stream(state.inner().clone());
    Ok(())
}

#[tauri::command]
async fn select_virtual_device(
    ctx: State<'_, AppContext>,
    name: String,
) -> Result<(), String> {
    let mut vo = ctx.virtual_output.lock().await;
    vo.select_device(name).map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_virtual_devices() -> Result<Vec<String>, String> {
    Ok(VirtualOutput::check_system_virtual_devices())
}

#[tauri::command]
async fn list_presets(ctx: State<'_, AppContext>) -> Result<Vec<Preset>, String> {
    Ok(ctx.profile_manager.lock().await.list_presets())
}

#[tauri::command]
async fn get_preset(ctx: State<'_, AppContext>, id: String) -> Result<Preset, String> {
    ctx.profile_manager
        .lock()
        .await
        .get_preset(&id)
        .ok_or_else(|| format!("Preset not found: {}", id))
}

#[tauri::command]
async fn blend_presets(
    ctx: State<'_, AppContext>,
    request: BlendRequest,
) -> Result<BlendResult, String> {
    ctx.profile_manager.lock().await.blend(&request)
}

#[tauri::command]
async fn blend_profiles(
    ctx: State<'_, AppContext>,
    profile_a: VoiceProfile,
    profile_b: VoiceProfile,
    weight: f32,
    method: InterpolationMethod,
) -> Result<VoiceProfile, String> {
    Ok(ctx
        .profile_manager
        .lock()
        .await
        .blend_custom(&profile_a, &profile_b, weight, method))
}

#[tauri::command]
async fn morph_path(
    ctx: State<'_, AppContext>,
    preset_a_id: String,
    preset_b_id: String,
    steps: usize,
    method: InterpolationMethod,
) -> Result<Vec<VoiceProfile>, String> {
    ctx.profile_manager
        .lock()
        .await
        .morph_path(&preset_a_id, &preset_b_id, steps, method)
}

#[tauri::command]
async fn apply_blend(
    ctx: State<'_, AppContext>,
    state: State<'_, AppState>,
    request: BlendRequest,
) -> Result<BlendResult, String> {
    let result = ctx.profile_manager.lock().await.blend(&request)?;
    *state.voice_profile.write() = result.blended.clone();
    Ok(result)
}

#[tauri::command]
async fn save_custom_preset(
    ctx: State<'_, AppContext>,
    preset: Preset,
) -> Result<(), String> {
    ctx.profile_manager.lock().await.add_preset(preset);
    Ok(())
}

#[tauri::command]
async fn delete_preset(
    ctx: State<'_, AppContext>,
    id: String,
) -> Result<bool, String> {
    Ok(ctx.profile_manager.lock().await.remove_preset(&id))
}

fn main() {
    env_logger::init();

    let app_state = AppState::new();

    tauri::Builder::default()
        .manage(app_state)
        .manage(AppContext {
            streamer: Mutex::new(AudioStreamer::new()),
            ai_engine: Mutex::new(AIEngine::new()),
            virtual_output: Mutex::new(VirtualOutput::new()),
            profile_manager: Mutex::new(ProfileManager::new()),
        })
        .invoke_handler(tauri::generate_handler![
            get_voice_profile,
            update_voice_profile,
            get_stream_status,
            list_input_devices,
            list_output_devices,
            list_virtual_devices,
            initialize_ai_engine,
            get_ai_engine_status,
            start_stream,
            stop_stream,
            select_virtual_device,
            check_virtual_devices,
            list_presets,
            get_preset,
            blend_presets,
            blend_profiles,
            morph_path,
            apply_blend,
            save_custom_preset,
            delete_preset,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
