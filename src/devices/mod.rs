pub mod bulb;
pub mod dimmer;
pub mod plug;

/// Convert a HAP brightness value (0–100 %) to Tuya brightness (10–1000).
pub fn hap_to_tuya_brightness(hap: i32) -> u64 {
    let clamped = hap.clamp(0, 100) as f64;
    // Map 0→10 and 100→1000 linearly
    (clamped / 100.0 * 990.0 + 10.0).round() as u64
}

/// Convert a Tuya brightness value (10–1000) to HAP brightness (0–100 %).
pub fn tuya_to_hap_brightness(tuya: u64) -> i32 {
    let clamped = tuya.clamp(10, 1000) as f64;
    ((clamped - 10.0) / 990.0 * 100.0).round() as i32
}
