use std::{collections::HashMap, sync::Arc};

use anyhow::Result;
use hap::{
    accessory::{lightbulb::LightbulbAccessory, AccessoryInformation},
    characteristic::AsyncCharacteristicCallbacks,
    futures::future::FutureExt,
};
use serde_json::json;
use tracing::{error, info};

use crate::{
    devices::{hap_to_tuya_brightness, tuya_to_hap_brightness},
    tuya::TuyaClient,
};

/// Feit Smart Wi-Fi LED Light Bulb
///
/// DPS mapping (newer Tuya protocol, 3.3):
///   20 → power state (bool)
///   22 → brightness   (10–1000, maps to HAP 0–100 %)
///
/// Older bulbs sometimes use DPS 1/3 instead of 20/22 — adjust
/// `POWER_DP` / `BRIGHT_DP` if your bulb doesn't respond.
const POWER_DP: &str = "20";
const BRIGHT_DP: &str = "22";

pub fn build(
    aid: u64,
    name: String,
    client: TuyaClient,
) -> Result<LightbulbAccessory> {
    let mut acc = LightbulbAccessory::new(aid, AccessoryInformation {
        name: name.clone(),
        ..Default::default()
    })?;

    let client = Arc::new(client);

    // --- power state read ---
    let c = Arc::clone(&client);
    let name_for_read = name.clone();
    acc.lightbulb
        .power_state
        .on_read_async(Some(move || {
            let c = Arc::clone(&c);
            let name = name_for_read.clone();
            async move {
                match c.get_dps().await {
                    Ok(dps) => {
                        let on = dps.get(POWER_DP).and_then(|v| v.as_bool());
                        info!("Bulb '{name}' power_state read: {on:?}");
                        Ok(on)
                    }
                    Err(e) => {
                        error!("Bulb '{name}' power_state read error: {e}");
                        Ok(None)
                    }
                }
            }
            .boxed()
        }));

    // --- power state write ---
    let c = Arc::clone(&client);
    acc.lightbulb
        .power_state
        .on_update_async(Some(move |_old: bool, new_val: bool| {
            let c = Arc::clone(&c);
            async move {
                let mut dps = HashMap::new();
                dps.insert(POWER_DP.to_string(), json!(new_val));
                if let Err(e) = c.set_dps(dps).await {
                    error!("Bulb power_state write error: {e}");
                }
                Ok(())
            }
            .boxed()
        }));

    // --- brightness read ---
    if let Some(brightness) = acc.lightbulb.brightness.as_mut() {
        let c = Arc::clone(&client);
        brightness.on_read_async(Some(move || {
            let c = Arc::clone(&c);
            async move {
                match c.get_dps().await {
                    Ok(dps) => {
                        let hap_brightness = dps
                            .get(BRIGHT_DP)
                            .and_then(|v| v.as_u64())
                            .map(tuya_to_hap_brightness);
                        Ok(hap_brightness)
                    }
                    Err(e) => {
                        error!("Bulb brightness read error: {e}");
                        Ok(None)
                    }
                }
            }
            .boxed()
        }));

        // --- brightness write ---
        let c = Arc::clone(&client);
        brightness.on_update_async(Some(move |_old: i32, new_val: i32| {
            let c = Arc::clone(&c);
            async move {
                let tuya_brightness = hap_to_tuya_brightness(new_val);
                let mut dps = HashMap::new();
                dps.insert(BRIGHT_DP.to_string(), json!(tuya_brightness));
                if let Err(e) = c.set_dps(dps).await {
                    error!("Bulb brightness write error: {e}");
                }
                Ok(())
            }
            .boxed()
        }));
    }

    Ok(acc)
}
