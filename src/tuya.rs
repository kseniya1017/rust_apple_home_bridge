use anyhow::{anyhow, Result};
use rust_tuyapi::{Payload, PayloadStruct, TuyaDevice};
use serde_json::Value;
use std::{collections::HashMap, net::IpAddr, str::FromStr, time::SystemTime};

/// Async-friendly wrapper around the synchronous `rust-tuyapi` client.
///
/// All network calls are dispatched via `tokio::task::spawn_blocking` so they
/// don't block the async runtime.  The struct is intentionally `Clone` so it
/// can be moved into HAP callback closures (which require `'static` ownership).
#[derive(Clone)]
pub struct TuyaClient {
    pub device_id: String,
    pub local_key: String,
    pub ip: String,
    pub version: String,
}

impl TuyaClient {
    pub fn new(device_id: String, local_key: String, ip: String, version: String) -> Self {
        Self {
            device_id,
            local_key,
            ip,
            version,
        }
    }

    /// Read the current DPS (data points) from the device.
    pub async fn get_dps(&self) -> Result<HashMap<String, Value>> {
        let client = self.clone();
        tokio::task::spawn_blocking(move || {
            let device = client.connect()?;
            let payload = client.empty_payload();
            let messages = device.get(payload, 0).map_err(|e| anyhow!("{e}"))?;
            for msg in &messages {
                if let rust_tuyapi::Payload::Struct(ref ps) = msg.payload {
                    if let Some(dps) = &ps.dps {
                        return Ok(dps.clone());
                    }
                }
            }
            Ok(HashMap::new())
        })
        .await?
    }

    /// Write one or more DPS values to the device.
    pub async fn set_dps(&self, dps: HashMap<String, Value>) -> Result<()> {
        let client = self.clone();
        tokio::task::spawn_blocking(move || {
            let device = client.connect()?;
            let payload = Payload::Struct(PayloadStruct {
                dev_id: client.device_id.clone(),
                gw_id: Some(client.device_id.clone()),
                uid: None,
                t: Some(unix_now()),
                dp_id: None,
                dps: Some(dps),
            });
            device.set(payload, 0).map_err(|e| anyhow!("{e}"))
        })
        .await?
    }

    fn connect(&self) -> Result<TuyaDevice> {
        let ip = IpAddr::from_str(&self.ip)
            .map_err(|e| anyhow!("Invalid IP '{}': {e}", self.ip))?;
        TuyaDevice::create(&self.version, Some(&self.local_key), ip)
            .map_err(|e| anyhow!("Failed to connect to Tuya device {}: {e}", self.ip))
    }

    fn empty_payload(&self) -> Payload {
        Payload::Struct(PayloadStruct {
            dev_id: self.device_id.clone(),
            gw_id: Some(self.device_id.clone()),
            uid: None,
            t: Some(unix_now()),
            dp_id: None,
            dps: None,
        })
    }
}

fn unix_now() -> u32 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as u32
}
