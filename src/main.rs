mod config;
mod devices;
mod tuya;

use anyhow::{Context, Result};
use hap::{
    accessory::{bridge::BridgeAccessory, AccessoryCategory, AccessoryInformation},
    server::{IpServer, Server},
    storage::{FileStorage, Storage},
    Config, MacAddress, Pin,
};
use tracing::info;

use config::DeviceType;
use tuya::TuyaClient;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("rust_apple_home_bridge=info".parse()?)
                .add_directive("hap=info".parse()?),
        )
        .init();

    let cfg = config::load("config.toml").context("Could not load config.toml")?;

    info!(
        "Starting bridge '{}' with {} device(s)",
        cfg.bridge.name,
        cfg.devices.len()
    );

    let bridge = BridgeAccessory::new(1, AccessoryInformation {
        name: cfg.bridge.name.clone(),
        ..Default::default()
    })?;

    let pin = parse_pin(&cfg.bridge.pin)
        .with_context(|| format!("Invalid PIN '{}' — must be 8 digits", cfg.bridge.pin))?;

    let mut storage = FileStorage::current_dir().await?;
    let hap_config = match storage.load_config().await {
        Ok(mut c) => {
            c.redetermine_local_ip();
            storage.save_config(&c).await?;
            c
        }
        Err(_) => {
            let c = Config {
                pin,
                name: cfg.bridge.name.clone(),
                device_id: MacAddress::new([0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]),
                category: AccessoryCategory::Bridge,
                ..Default::default()
            };
            storage.save_config(&c).await?;
            c
        }
    };

    let server = IpServer::new(hap_config, storage).await?;
    server.add_accessory(bridge).await?;

    for (i, dev) in cfg.devices.iter().enumerate() {
        // Accessory IDs start at 2 (1 is the bridge itself)
        let aid = (i + 2) as u64;
        let client = TuyaClient::new(
            dev.device_id.clone(),
            dev.local_key.clone(),
            dev.ip.clone(),
            dev.protocol_version.clone(),
        );

        info!("Adding {:?} device '{}' at {} (aid={aid})", dev.device_type, dev.name, dev.ip);

        match dev.device_type {
            DeviceType::Bulb => {
                let acc = devices::bulb::build(aid, dev.name.clone(), client)?;
                server.add_accessory(acc).await?;
            }
            DeviceType::Dimmer => {
                let acc = devices::dimmer::build(aid, dev.name.clone(), client)?;
                server.add_accessory(acc).await?;
            }
            DeviceType::Plug => {
                let acc = devices::plug::build(aid, dev.name.clone(), client)?;
                server.add_accessory(acc).await?;
            }
        }
    }

    info!("Bridge running — open Apple Home and scan for '{}'", cfg.bridge.name);
    server.run_handle().await?;

    Ok(())
}

/// Parse an 8-digit PIN string like "11122333" into a `Pin`.
fn parse_pin(s: &str) -> Result<Pin> {
    let digits: Vec<u8> = s
        .chars()
        .filter(|c| c.is_ascii_digit())
        .map(|c| c as u8 - b'0')
        .collect();

    anyhow::ensure!(
        digits.len() == 8,
        "PIN must have exactly 8 digits, got {}",
        digits.len()
    );

    Ok(Pin::new([
        digits[0], digits[1], digits[2], digits[3],
        digits[4], digits[5], digits[6], digits[7],
    ])?)
}
