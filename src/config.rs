use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub bridge: BridgeConfig,
    #[serde(default)]
    pub devices: Vec<DeviceConfig>,
}

#[derive(Debug, Deserialize)]
pub struct BridgeConfig {
    pub name: String,
    /// 8-digit PIN shown in Apple Home when pairing, e.g. "11122333"
    pub pin: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DeviceConfig {
    pub name: String,
    /// Tuya device ID (from the Smart Life / Feit app + Tuya IoT cloud)
    pub device_id: String,
    /// Tuya local encryption key (from Tuya IoT cloud)
    pub local_key: String,
    /// Device IP address on your local network
    pub ip: String,
    #[serde(rename = "type")]
    pub device_type: DeviceType,
    /// Tuya protocol version. Defaults to "3.3". Use "3.1" for older devices.
    #[serde(default = "default_protocol_version")]
    pub protocol_version: String,
}

fn default_protocol_version() -> String {
    "3.3".to_string()
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DeviceType {
    /// Feit Smart Wi-Fi LED Light Bulb — on/off + brightness
    Bulb,
    /// Feit Smart Wi-Fi Dimmer Switch — on/off + brightness
    Dimmer,
    /// Feit Indoor Smart Wi-Fi Plug — on/off only
    Plug,
}

pub fn load(path: &str) -> Result<Config> {
    let contents = fs::read_to_string(path)
        .with_context(|| format!("Failed to read config file: {path}"))?;
    toml::from_str(&contents).with_context(|| format!("Failed to parse config file: {path}"))
}
