use crate::ring_buffer::SharedRingBuffer;
use crate::AppState;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{StreamConfig, SampleFormat, SupportedStreamConfig};
use log::{debug, error, info, warn};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use thiserror::Error;
use tokio::sync::oneshot;

const PREBUFFER_MIN_MS: f64 = 50.0;
const PREBUFFER_TARGET_MS: f64 = 100.0;
const BUFFER_CAPACITY_MS: f64 = 500.0;
const PROCESS_THREAD_SLEEP_US: u64 = 1000;
const MAX_UNDERRUNS_BEFORE_WARNING: u64 = 500;

#[derive(Error, Debug)]
pub enum AudioError {
    #[error("Audio device not found: {0}")]
    DeviceNotFound(String),
    #[error("Failed to build stream: {0}")]
    StreamBuild(String),
    #[error("Stream error: {0}")]
    Stream(String),
    #[error("Invalid config: {0}")]
    InvalidConfig(String),
    #[error("Sample rate mismatch: input {input} Hz, output {output} Hz")]
    SampleRateMismatch { input: u32, output: u32 },
}

pub struct AudioStreamer {
    host: cpal::Host,
    shutdown_tx: Option<oneshot::Sender<()>>,
}

impl AudioStreamer {
    pub fn new() -> Self {
        let host = cpal::default_host();
        Self {
            host,
            shutdown_tx: None,
        }
    }

    pub fn list_input_devices(&self) -> Vec<String> {
        self.host
            .input_devices()
            .map(|devices| {
                devices
                    .filter_map(|d| d.name().ok())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn list_output_devices(&self) -> Vec<String> {
        self.host
            .output_devices()
            .map(|devices| {
                devices
                    .filter_map(|d| d.name().ok())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn find_input_device(&self, name: Option<&str>) -> Result<cpal::Device, AudioError> {
        if let Some(name) = name {
            self.host
                .input_devices()
                .map_err(|e| AudioError::DeviceNotFound(e.to_string()))?
                .find(|d| d.name().map(|n| n == name).unwrap_or(false))
                .ok_or_else(|| AudioError::DeviceNotFound(name.to_string()))
        } else {
            self.host
                .default_input_device()
                .ok_or_else(|| AudioError::DeviceNotFound("default input".to_string()))
        }
    }

    fn find_output_device(&self, name: Option<&str>) -> Result<cpal::Device, AudioError> {
        if let Some(name) = name {
            self.host
                .output_devices()
                .map_err(|e| AudioError::DeviceNotFound(e.to_string()))?
                .find(|d| d.name().map(|n| n == name).unwrap_or(false))
                .ok_or_else(|| AudioError::DeviceNotFound(name.to_string()))
        } else {
            self.host
                .default_output_device()
                .ok_or_else(|| AudioError::DeviceNotFound("default output".to_string()))
        }
    }

    fn supported_input_config(
        &self,
        device: &cpal::Device,
    ) -> Result<SupportedStreamConfig, AudioError> {
        let config = device
            .default_input_config()
            .map_err(|e| AudioError::InvalidConfig(e.to_string()))?;
        Ok(config)
    }

    fn supported_output_config(
        &self,
        device: &cpal::Device,
    ) -> Result<SupportedStreamConfig, AudioError> {
        let config = device
            .default_output_config()
            .map_err(|e| AudioError::InvalidConfig(e.to_string()))?;
        Ok(config)
    }

    fn compute_buffer_sizes(sample_rate: u32) -> (usize, usize, usize) {
        let sr = sample_rate as f64;
        let capacity = (BUFFER_CAPACITY_MS / 1000.0 * sr) as usize;
        let target = (PREBUFFER_TARGET_MS / 1000.0 * sr) as usize;
        let min = (PREBUFFER_MIN_MS / 1000.0 * sr) as usize;
        (capacity, target, min)
    }

    pub async fn start_stream(
        &mut self,
        state: Arc<AppState>,
        input_device: Option<String>,
        output_device: Option<String>,
    ) -> Result<(), AudioError> {
        let input_dev = self.find_input_device(input_device.as_deref())?;
        let output_dev = self.find_output_device(output_device.as_deref())?;

        let input_config = self.supported_input_config(&input_dev)?;
        let output_config = self.supported_output_config(&output_dev)?;

        let input_sample_rate = input_config.sample_rate().0;
        let output_sample_rate = output_config.sample_rate().0;

        if input_sample_rate != output_sample_rate {
            return Err(AudioError::SampleRateMismatch {
                input: input_sample_rate,
                output: output_sample_rate,
            });
        }

        let sample_rate = input_sample_rate;
        info!(
            "Starting audio stream - input: {} ({} Hz), output: {} ({} Hz)",
            input_dev.name().unwrap_or_default(),
            sample_rate,
            output_dev.name().unwrap_or_default(),
            output_sample_rate
        );

        let (capacity, target, min) = Self::compute_buffer_sizes(sample_rate);
        info!(
            "Audio buffer configuration: capacity={} samples ({:.0}ms), target={} ({:.0}ms), min={} ({:.0}ms)",
            capacity, BUFFER_CAPACITY_MS, target, PREBUFFER_TARGET_MS, min, PREBUFFER_MIN_MS
        );

        let raw_buffer: SharedRingBuffer = Arc::new(RingBuffer::new(capacity));
        let processed_buffer: SharedRingBuffer = Arc::new(RingBuffer::new(capacity));

        {
            let mut status = state.stream_status.write();
            status.is_running = true;
            status.input_device = input_dev.name().ok();
            status.output_device = output_dev.name().ok();
            status.sample_rate = sample_rate;
            status.buffer_utilization = 0.0;
            status.buffer_available = 0;
            status.underrun_count = 0;
            status.xruns = 0;
        }

        let (shutdown_tx, mut shutdown_rx) = oneshot::channel::<()>();
        self.shutdown_tx = Some(shutdown_tx);

        let raw_buffer_clone = raw_buffer.clone();
        let processed_buffer_clone = processed_buffer.clone();

        let input_stream = self.build_input_stream(&input_dev, input_config, raw_buffer_clone)?;

        let output_stream = self.build_output_stream(&output_dev, output_config, processed_buffer_clone)?;

        Self::spawn_processing_thread(
            raw_buffer.clone(),
            processed_buffer.clone(),
            state.clone(),
            target,
        );

        Self::spawn_stats_thread(state.clone(), processed_buffer.clone());

        input_stream.play().map_err(|e| AudioError::Stream(e.to_string()))?;
        output_stream.play().map_err(|e| AudioError::Stream(e.to_string()))?;

        *state.is_streaming.write() = true;

        tokio::spawn(async move {
            let _ = &input_stream;
            let _ = &output_stream;
            tokio::select! {
                _ = &mut shutdown_rx => {
                    info!("Shutting down audio stream");
                }
            }
        });

        Ok(())
    }

    fn spawn_processing_thread(
        raw_buffer: SharedRingBuffer,
        processed_buffer: SharedRingBuffer,
        state: Arc<AppState>,
        _prebuffer_target: usize,
    ) {
        thread::Builder::new()
            .name("audio-process".to_string())
            .spawn(move || {
                info!("Audio processing thread started");

                let mut process_chunk = vec![0.0; 1024];
                let mut last_underrun_warn = 0u64;

                loop {
                    if !*state.is_streaming.read() {
                        break;
                    }

                    let available = raw_buffer.available();

                    if available < process_chunk.len() {
                        thread::sleep(Duration::from_micros(PROCESS_THREAD_SLEEP_US));
                        continue;
                    }

                    let read = raw_buffer.read(&mut process_chunk);
                    if read == 0 {
                        continue;
                    }

                    if read < process_chunk.len() {
                        process_chunk[read..].fill(0.0);
                    }

                    let profile = state.voice_profile.read();
                    let processed = crate::ai_engine::process_audio(&process_chunk, &profile);

                    let written = processed_buffer.write(&processed);

                    if written < processed.len() {
                        let mut status = state.stream_status.write();
                        status.xruns += 1;
                        if status.xruns % 100 == 0 {
                            warn!(
                                "Processed buffer overflow: dropped {} samples (xrun count: {})",
                                processed.len() - written,
                                status.xruns
                            );
                        }
                    }

                    let current_underruns = processed_buffer.underrun_count();
                    if current_underruns > last_underrun_warn + MAX_UNDERRUNS_BEFORE_WARNING {
                        last_underrun_warn = current_underruns;
                        let stats = processed_buffer.stats();
                        warn!(
                            "High underrun rate detected: {} total underruns, buffer util: {:.1}%",
                            current_underruns,
                            stats.utilization * 100.0
                        );
                    }
                }

                info!("Audio processing thread stopped");
            })
            .expect("Failed to spawn audio processing thread");
    }

    fn spawn_stats_thread(state: Arc<AppState>, processed_buffer: SharedRingBuffer) {
        thread::Builder::new()
            .name("audio-stats".to_string())
            .spawn(move || {
                loop {
                    if !*state.is_streaming.read() {
                        break;
                    }

                    let stats = processed_buffer.stats();

                    {
                        let mut status = state.stream_status.write();
                        status.buffer_utilization = stats.utilization;
                        status.buffer_available = stats.available;
                        status.underrun_count = stats.underrun_count;
                    }

                    debug!("{}", stats);
                    thread::sleep(Duration::from_millis(500));
                }
            })
            .expect("Failed to spawn audio stats thread");
    }

    fn build_input_stream(
        &self,
        device: &cpal::Device,
        config: SupportedStreamConfig,
        raw_buffer: SharedRingBuffer,
    ) -> Result<cpal::Stream, AudioError> {
        let err_fn = |err| {
            error!("Input stream error: {}", err);
        };

        let stream = match config.sample_format() {
            SampleFormat::F32 => {
                let stream_config: StreamConfig = config.into();
                device
                    .build_input_stream(
                        &stream_config,
                        move |data: &[f32], _| {
                            raw_buffer.write(data);
                        },
                        err_fn,
                        None,
                    )
                    .map_err(|e| AudioError::StreamBuild(e.to_string()))?
            }
            SampleFormat::I16 => {
                let stream_config: StreamConfig = config.into();
                let mut scratch = Vec::with_capacity(8192);
                device
                    .build_input_stream(
                        &stream_config,
                        move |data: &[i16], _| {
                            scratch.clear();
                            scratch.extend(data.iter().map(|&s| s as f32 / i16::MAX as f32));
                            raw_buffer.write(&scratch);
                        },
                        err_fn,
                        None,
                    )
                    .map_err(|e| AudioError::StreamBuild(e.to_string()))?
            }
            SampleFormat::U16 => {
                let stream_config: StreamConfig = config.into();
                let mut scratch = Vec::with_capacity(8192);
                device
                    .build_input_stream(
                        &stream_config,
                        move |data: &[u16], _| {
                            scratch.clear();
                            scratch.extend(
                                data.iter()
                                    .map(|&s| (s as f32 / u16::MAX as f32) * 2.0 - 1.0),
                            );
                            raw_buffer.write(&scratch);
                        },
                        err_fn,
                        None,
                    )
                    .map_err(|e| AudioError::StreamBuild(e.to_string()))?
            }
            _ => return Err(AudioError::InvalidConfig("Unsupported sample format".to_string())),
        };

        Ok(stream)
    }

    fn build_output_stream(
        &self,
        device: &cpal::Device,
        config: SupportedStreamConfig,
        processed_buffer: SharedRingBuffer,
    ) -> Result<cpal::Stream, AudioError> {
        let err_fn = |err| {
            error!("Output stream error: {}", err);
        };

        let stream = match config.sample_format() {
            SampleFormat::F32 => {
                let stream_config: StreamConfig = config.into();
                device
                    .build_output_stream(
                        &stream_config,
                        move |data: &mut [f32], _| {
                            let read = processed_buffer.read(data);
                            if read < data.len() {
                                data[read..].fill(0.0);
                            }
                        },
                        err_fn,
                        None,
                    )
                    .map_err(|e| AudioError::StreamBuild(e.to_string()))?
            }
            SampleFormat::I16 => {
                let stream_config: StreamConfig = config.into();
                let mut scratch = vec![0.0; 4096];
                device
                    .build_output_stream(
                        &stream_config,
                        move |data: &mut [i16], _| {
                            if scratch.len() < data.len() {
                                scratch.resize(data.len(), 0.0);
                            }
                            let read = processed_buffer.read(&mut scratch[..data.len()]);
                            for i in 0..data.len() {
                                data[i] = if i < read {
                                    (scratch[i] * i16::MAX as f32) as i16
                                } else {
                                    0
                                };
                            }
                        },
                        err_fn,
                        None,
                    )
                    .map_err(|e| AudioError::StreamBuild(e.to_string()))?
            }
            SampleFormat::U16 => {
                let stream_config: StreamConfig = config.into();
                let mut scratch = vec![0.0; 4096];
                device
                    .build_output_stream(
                        &stream_config,
                        move |data: &mut [u16], _| {
                            if scratch.len() < data.len() {
                                scratch.resize(data.len(), 0.0);
                            }
                            let read = processed_buffer.read(&mut scratch[..data.len()]);
                            for i in 0..data.len() {
                                data[i] = if i < read {
                                    ((scratch[i] * 0.5 + 0.5) * u16::MAX as f32) as u16
                                } else {
                                    u16::MAX / 2
                                };
                            }
                        },
                        err_fn,
                        None,
                    )
                    .map_err(|e| AudioError::StreamBuild(e.to_string()))?
            }
            _ => return Err(AudioError::InvalidConfig("Unsupported sample format".to_string())),
        };

        Ok(stream)
    }

    pub fn stop_stream(&mut self, state: Arc<AppState>) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        *state.is_streaming.write() = false;
        let mut status = state.stream_status.write();
        status.is_running = false;
        status.buffer_utilization = 0.0;
        status.buffer_available = 0;
        info!("Audio stream stopped - total underruns: {}, xruns: {}",
            status.underrun_count, status.xruns);
    }

    pub fn is_running(&self, state: &Arc<AppState>) -> bool {
        *state.is_streaming.read()
    }
}
