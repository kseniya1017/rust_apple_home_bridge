# Copilot Instructions

## Project Overview

Rust bridge that exposes **Feit Smart Wi-Fi devices** (LED bulb, dimmer switch, smart plug) to **Apple HomeKit** via the HomeKit Accessory Protocol (HAP). The bridge runs as a local server on the same network as the Apple devices and Feit hardware.

## Build & Test

```sh
# Build
cargo build

# Run (requires config.toml with real device credentials)
cargo run

# Test (full suite)
cargo test

# Run a single test by name
cargo test test_name

# Run tests in a specific module
cargo test module_name::

# Check without building artifacts
cargo check

# Lint
cargo clippy -- -D warnings

# Format
cargo fmt

# Format check (CI-friendly)
cargo fmt -- --check
```

## Architecture

```
main.rs          — loads config.toml, creates IpServer (HAP bridge), adds accessories, runs
config.rs        — TOML config types: BridgeConfig + DeviceConfig (DeviceType enum)
tuya.rs          — async TuyaClient wrapping synchronous rust-tuyapi via spawn_blocking
devices/
  mod.rs         — brightness conversion helpers (HAP 0–100% ↔ Tuya 10–1000)
  bulb.rs        — Feit LED bulb → LightbulbAccessory (DPS 20=power, 22=brightness)
  dimmer.rs      — Feit dimmer switch → LightbulbAccessory (DPS 1=power, 2=brightness)
  plug.rs        — Feit smart plug → OutletAccessory (DPS 1=power)
config.toml      — device list with Tuya credentials (example/template, not secret)
```

**Data flow:** Apple Home → HAP (hap crate, mDNS + encrypted HTTP) → `on_read/on_update` callbacks → `TuyaClient` → `spawn_blocking` → `rust-tuyapi` TCP → Feit device

## Key Conventions

- **HAP accessory IDs**: Bridge is `aid=1`; devices start at `aid=2` in config order.
- **Tuya DPS keys are strings**: e.g. `"1"`, `"20"`. `rust-tuyapi` uses `HashMap<String, serde_json::Value>`.
- **HAP callbacks are `'static + Send`**: capture device state via `Arc<TuyaClient>` cloned per closure.
- **Sync Tuya calls go through `spawn_blocking`**: all `TuyaClient` methods are `async` and internally call `tokio::task::spawn_blocking`.
- **Protocol version**: Most Feit devices use `"3.3"`. Older devices may need `"3.1"` in `config.toml`.
- **DPS numbering**: Newer bulbs use DPS `20`/`22`; older ones use `1`/`3`. Constants `POWER_DP`/`BRIGHT_DP` at the top of each device file make this easy to change.
- **HAP pairing state** is persisted by the `hap` crate as JSON files in the working directory — excluded from git via `.gitignore`.

## Getting Device Credentials

Feit devices use the Tuya platform. To get `device_id` and `local_key`:

```sh
pip install tinytuya
python -m tinytuya wizard   # follow prompts → generates devices.json
```

Requires a free [Tuya IoT developer account](https://iot.tuya.com) with your app account linked.

