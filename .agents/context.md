# Project Context: `matterd`

> **For any AI agent picking up this project:** Read the **Collaboration Style** section first before making any edits or writing code.

---

## Collaboration Style (IMPORTANT)

- **Role:** Guide / mentor — **do NOT write the implementation code for the user.**
- **Workflow:** Walk through the project **step by step**. Point the user to relevant documentation, crate APIs, reference examples, concepts, and gotchas so they can read, experiment, and write the code themselves.
- **When to intervene:** Review the user's ideas/code when they share them, answer questions, explain concepts, and help debug if they get stuck.

---

## Project Goal

Build a **pure, generic, modular Matter-to-MQTT daemon (`matterd`) in Rust** using [`rs-matter`](https://github.com/project-chip/rs-matter) that runs as multiple independent **OpenRC** service instances on a **Raspberry Pi 3 running Alpine Linux**.

### Finalized Architecture (Option 1: Generic `matterd` + Local MQTT)

- **`matterd` knows zero vendor/device-specific logic** (no WoL code, no Nest SDM code). It only bridges standard Matter device types (`on_off`, `thermostat`, etc.) to a local **Mosquitto** MQTT broker on `127.0.0.1:1883`.
- **Standalone Adapters (decided/built later, language-agnostic — Rust, Go, etc.):** Separate processes talk to `matterd` via MQTT topics (`<base>/set` and retained `<base>/state`).
- **2 OpenRC Instances of the Same `matterd` Binary:**
  1. **`matterd.nest`** — Matter **Thermostat** (`0x0301`, Thermostat cluster `0x0201`), paired with **Apple Home only** (avoids duplicating Nest inside Google Home).
  2. **`matterd.wol`** — Matter **On/Off Plug-in Unit** (`0x010A`, On/Off cluster `0x0006`), paired with **both Apple Home and Google Home** (Matter Multi-Admin).

### Planned `matterd` Repo Layout

```text
matterd/
├── Cargo.toml
├── .agents/context.md
├── configs/                  # Example TOML configs (onoff.example.toml, thermostat.example.toml)
├── openrc/                   # Alpine OpenRC multiplexed init script + conf.d example
└── src/
    ├── main.rs               # CLI (--config), logging, load config, dispatch by device type
    ├── config.rs             # [matter], [mqtt], [device] serde config structs
    ├── core/mod.rs           # Shared Matter stack: Endpoint 0, persistence, UDP, mDNS
    ├── mqtt/mod.rs           # Async MQTT client wrapper (connect/reconnect, pub/sub)
    └── devices/
        ├── mod.rs
        ├── on_off.rs         # Generic Matter On/Off Plug-in Unit <-> MQTT
        └── thermostat.rs     # Generic Matter Thermostat <-> MQTT
```

---

## Key Technical Notes & Gotchas

- **Matter Device Type for Switch/WoL:** Use **On/Off Plug-in Unit (`0x010A`)**, **not** Generic Switch (`0x000F`) (which is a stateless input button).
- **Multi-Instance Isolation (on one Pi 3):** Each `matterd` instance needs its own:
  - Matter UDP port (e.g., `5540`, `5541`), advertised via mDNS.
  - Persistent Matter storage path (never shared, survives restarts).
  - Unique commissioning identity (discriminator, passcode, unique serial number / unique ID in `BasicInformation`).
  - Compatible mDNS coexistence on Alpine.
- **MQTT Local Binding:** Bind Mosquitto to loopback **`127.0.0.1:1883`** (NOT `172.0.0.0/24` which is public IP space). Use separate `/set` (commands: `matterd` → adapter) and retained `/state` (updates: adapter → `matterd`) topics to avoid echo loops.
- **Target Platform (Raspberry Pi 3 + Alpine Linux):**
  - `musl` static binary (`aarch64-unknown-linux-musl` or `armv7-unknown-linux-musleabihf` — check `uname -m`).
  - Prefer pure-Rust crates (no OpenSSL/C deps) for painless static cross-compilation.
  - OpenRC multiplexed service (`/etc/init.d/matterd` symlinked to `matterd.wol`, `matterd.nest`) using `supervise-daemon` (foreground process, `$RC_SVCNAME`-isolated PID/log paths, `after mosquitto`).

---

## Roadmap

- [x] **Step 1 — Architecture & `rs-matter` Mental Model** (Decided: generic `matterd` + local MQTT on `127.0.0.1:1883`; adapters deferred until `matterd` works)
- [ ] **Step 2 — Daemon Skeleton: Config, CLI, Logging & MQTT Contract** *(Current Step)*
- [ ] **Step 3 — Core Matter Runner + First Device Type (`on_off` ↔ MQTT)** (Test end-to-end with `mosquitto_pub`/`mosquitto_sub` + Apple Home & Google Home Multi-Admin)
- [ ] **Step 4 — Cross-Compile & Deploy on Pi 3 + Alpine + OpenRC** (Static `musl` binary, Mosquitto + IPv6/mDNS check, multiplexed `supervise-daemon` service)
- [ ] **Step 5 — Second Device Type (`thermostat` ↔ MQTT)** (Implement Matter Thermostat cluster + test via `mosquitto_pub`/`mosquitto_sub` + Apple Home)
- [ ] **Step 6 — Build Standalone Adapters** (WoL adapter + Nest SDM adapter in Rust or Go)

---

## Current Status (Step 2)

**Status:** Project initialized (`Cargo.toml` with Rust edition 2024, no dependencies yet). Architecture locked in as generic Matter-to-MQTT daemon.

**Next Up (Step 2 Tasks for User):**
1. Choose initial dependencies (CLI parser, config/TOML + serde, logging/tracing, async runtime, pure-Rust MQTT client).
2. Design the TOML config schema (`[matter]`, `[mqtt]`, `[device]`) and MQTT topic/JSON schema (`/set` vs retained `/state`).
3. Implement `src/config.rs` and `src/main.rs` so `matterd --config configs/onoff.example.toml` parses, validates, and logs the loaded config cleanly.
