use std::{collections::HashMap, sync::Arc};

use anyhow::Result;
use hap::{
    accessory::{outlet::OutletAccessory, AccessoryInformation},
    characteristic::AsyncCharacteristicCallbacks,
    futures::future::FutureExt,
};
use serde_json::json;
use tracing::{error, info};

use crate::tuya::TuyaClient;

/// Feit Indoor Smart Wi-Fi Plug
///
/// DPS mapping:
///   1 → on/off (bool)
const POWER_DP: &str = "1";

pub fn build(aid: u64, name: String, client: TuyaClient) -> Result<OutletAccessory> {
    let mut acc = OutletAccessory::new(aid, AccessoryInformation {
        name: name.clone(),
        ..Default::default()
    })?;

    let client = Arc::new(client);

    // --- power state read ---
    let c = Arc::clone(&client);
    let name_for_read = name.clone();
    acc.outlet
        .power_state
        .on_read_async(Some(move || {
            let c = Arc::clone(&c);
            let name = name_for_read.clone();
            async move {
                match c.get_dps().await {
                    Ok(dps) => {
                        let on = dps.get(POWER_DP).and_then(|v| v.as_bool());
                        info!("Plug '{name}' power_state read: {on:?}");
                        Ok(on)
                    }
                    Err(e) => {
                        error!("Plug '{name}' power_state read error: {e}");
                        Ok(None)
                    }
                }
            }
            .boxed()
        }));

    // --- power state write ---
    let c = Arc::clone(&client);
    acc.outlet
        .power_state
        .on_update_async(Some(move |_old: bool, new_val: bool| {
            let c = Arc::clone(&c);
            async move {
                let mut dps = HashMap::new();
                dps.insert(POWER_DP.to_string(), json!(new_val));
                if let Err(e) = c.set_dps(dps).await {
                    error!("Plug power_state write error: {e}");
                }
                Ok(())
            }
            .boxed()
        }));

    Ok(acc)
}
