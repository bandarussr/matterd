# Project Context: `matterd`

> **For any AI agent picking up this project:** Read the **Collaboration Style** section first before making any edits or writing code.

---

## Collaboration Style (IMPORTANT)

- **Role:** Guide / mentor — **do NOT write the implementation code for the user.**
- **Workflow:** Walk through the project **step by step**. Point the user to relevant documentation, crate APIs, reference examples, concepts, and gotchas so they can read, experiment, and write the code themselves.
- **When to intervene:** Review the user's ideas/code when they share them, answer questions, explain concepts, and help debug if they get stuck.

---

## Project Goal

Build a **modular Matter daemon (`matterd`) in Rust** using [`rs-matter`](https://github.com/project-chip/rs-matter) that runs as multiple independent **OpenRC** service instances on a **Raspberry Pi 3 running Alpine Linux**.

### Target Deployment (2 Instances of the Same Binary)

1. **Instance 1 — Nest SDM Thermostat Bridge (`matterd.nest`)**
   - Connects to the Google Nest Smart Device Management (SDM) API.
   - Exposes the thermostat as a Matter **Thermostat** (`0x0301`, Thermostat cluster `0x0201`) to rebroadcast it into **Apple Home**.
2. **Instance 2 — Wake-on-LAN Switch (`matterd.wol`)**
   - Exposes a Matter **On/Off Plug-in Unit** (`0x010A`, On/Off cluster `0x0006`) that sends Wake-on-LAN magic packets to wake the user's computer from away.
   - Commissioned into **both Apple Home and Google Home** (Matter Multi-Admin).

---

## Key Technical Notes & Gotchas

- **Matter Device Type for WoL:** Use **On/Off Plug-in Unit (`0x010A`)** (or On/Off Light), **not** Generic Switch (`0x000F`) — Generic Switch is a stateless physical input button, not a controllable toggle.
- **Multi-Instance Isolation (on one Pi 3):** Each running daemon instance must have its own:
  - Matter UDP port (e.g., `5540`, `5541`), advertised via mDNS.
  - Persistent Matter storage path (fabric credentials/keys must survive restarts and never be shared between instances).
  - Unique commissioning identity (discriminator, passcode, and unique serial number / unique ID in `BasicInformation`).
  - Compatible mDNS setup so both instances advertise cleanly on the same host.
- **Target Platform (Raspberry Pi 3 + Alpine Linux):**
  - Uses `musl` libc (`aarch64-unknown-linux-musl` or `armv7-unknown-linux-musleabihf` — TBD via `uname -m`).
  - Prefer pure-Rust dependencies where possible (e.g., `rustls`, pure-Rust crypto/mDNS) to keep static cross-compilation clean.
  - Ensure IPv6 and mDNS (UDP 5353) work cleanly on Alpine.
  - Use OpenRC **multiplexed services** (`/etc/init.d/matterd` symlinked to `matterd.wol` and `matterd.nest`, reading `/etc/conf.d/matterd.<instance>` or `/etc/matterd/<instance>.toml`) with `supervise-daemon` (daemon runs in foreground, isolated PID/log paths via `$RC_SVCNAME`).

---

## Roadmap

- [ ] **Step 1 — Explore `rs-matter` & Design Modular Architecture** *(Current Step)*
- [ ] **Step 2 — Minimal Daemon Skeleton + Persistence** (CLI/config loader, logging, persistent Matter KV storage)
- [ ] **Step 3 — First Module: Wake-on-LAN Device** (Matter On/Off endpoint + WoL sender + Apple Home & Google Home Multi-Admin commissioning)
- [ ] **Step 4 — Cross-Compile & Deploy on Pi 3 + Alpine + OpenRC** (static `musl` binary, mDNS/IPv6 check, OpenRC multiplexed `supervise-daemon` service)
- [ ] **Step 5 — Second Module: Nest SDM Thermostat** (Google Device Access / OAuth2 + SDM API + Matter Thermostat cluster + running both instances side by side)

---

## Current Status & Open Decisions (Step 1)

**Status:** Project initialized (`Cargo.toml` with Rust edition 2024, no dependencies yet). User is starting Step 1 research.

**Step 1 Tasks for User:**
1. Review `project-chip/rs-matter` (especially `examples/src/bin/onoff_light.rs` and `docs.rs/rs-matter`) to understand:
   - Transport/stack startup, UDP socket, and mDNS backend options
   - Endpoint/cluster declarations and custom cluster handlers
   - Persistent storage (`Persist` / `FilePersist`)
   - Async runtime and feature flags on Linux
2. Check Pi 3 architecture with `uname -m`.
3. Decide initial architecture details:
   - Config file structure (e.g., TOML with `[matter]` + tagged `[device]` section)
   - WoL switch state behavior (momentary auto-reset to Off vs. polling/probing PC state)
   - Async runtime choice (e.g., `tokio` vs `async-io`/`smol`/`embassy`)

**Recorded Decisions:**
- *(None finalized yet — update this section as decisions are made.)*
