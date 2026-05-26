use log::{info, warn};
use std::sync::Arc;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum VirtualOutputError {
    #[error("Device not found: {0}")]
    DeviceNotFound(String),
    #[error("Failed to initialize: {0}")]
    InitializationFailed(String),
}

pub struct VirtualOutput {
    device_name: Option<String>,
    is_active: bool,
}

impl VirtualOutput {
    pub fn new() -> Self {
        Self {
            device_name: None,
            is_active: false,
        }
    }

    pub fn list_devices(&self) -> Vec<String> {
        let mut devices = Vec::new();

        if let Ok(output_devices) = cpal::default_host().output_devices() {
            for device in output_devices {
                if let Ok(name) = device.name() {
                    if is_virtual_device(&name) {
                        devices.push(name);
                    }
                }
            }
        }

        if devices.is_empty() {
            warn!("No virtual audio devices detected. Install BlackHole or Loopback.");
        }

        devices
    }

    pub fn select_device(&mut self, name: String) -> Result<(), VirtualOutputError> {
        info!("Selected virtual output device: {}", name);
        self.device_name = Some(name);
        self.is_active = true;
        Ok(())
    }

    pub fn get_device_name(&self) -> Option<&str> {
        self.device_name.as_deref()
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.device_name = None;
    }

    pub fn check_system_virtual_devices() -> Vec<String> {
        let mut virtual_devices = Vec::new();

        let known_virtual_patterns = [
            "BlackHole",
            "Loopback",
            "VB-Cable",
            "Virtual",
            "Null Audio",
            "Soundflower",
            "Synchronous Audio Router",
            "VBAN",
        ];

        if let Ok(output_devices) = cpal::default_host().output_devices() {
            for device in output_devices {
                if let Ok(name) = device.name() {
                    for pattern in &known_virtual_patterns {
                        if name.contains(pattern) {
                            virtual_devices.push(name);
                            break;
                        }
                    }
                }
            }
        }

        virtual_devices
    }
}

fn is_virtual_device(name: &str) -> bool {
    let patterns = [
        "BlackHole",
        "Loopback",
        "VB-Cable",
        "Virtual",
        "Null Audio",
        "Soundflower",
    ];
    patterns.iter().any(|p| name.contains(p))
}

impl Default for VirtualOutput {
    fn default() -> Self {
        Self::new()
    }
}
