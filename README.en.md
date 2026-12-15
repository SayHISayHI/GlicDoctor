# GlicDoctor

**Diagnose & safely fix Chrome "Ask Gemini" (`Gemini in Chrome` / `GLIC`) regional lockouts on Windows.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-1b1a18)](#)
[![Release](https://img.shields.io/github/v/release/SayHISayHI/GlicDoctor?color=e2471d&label=Download)](https://github.com/SayHISayHI/GlicDoctor/releases/latest)
[![Built With](https://img.shields.io/badge/Tauri%20v2-Rust%20%2B%20React-1b1a18)](#)
[![License: MIT](https://img.shields.io/badge/License-MIT-396e52)](#license)

[简体中文](./README.md) | English

> `gemini.google.com` opens normally in the browser, yet the **Ask Gemini** button in Chrome's toolbar is missing or shows *"Gemini in Chrome isn't available"*?  
> **GlicDoctor** pinpoints the exact blocking layer in seconds and provides **automatic timestamped snapshots, one-click safe patching, instant rollback, and sanitized share cards**.

---

## Download (Windows 10 / 11 x64)

- **Portable Executable**: [**Download `GlicDoctor-windows-x64.exe`**](https://github.com/SayHISayHI/GlicDoctor/releases/latest/download/GlicDoctor-windows-x64.exe) ([All Releases](https://github.com/SayHISayHI/GlicDoctor/releases))
- Single standalone portable binary (~13 MB), no installer required.

> **Windows SmartScreen Notice**: Because this open-source utility does not include a commercial code-signing certificate, Windows may display *"Windows protected your PC"* on first launch. Click **More info → Run anyway**, or build directly from source below.  
> **Safety Guarantee**: GlicDoctor runs **read-only diagnostics** on launch. File patching is blocked until Chrome exits completely and automatically saves a full timestamped snapshot beforehand.

---

## Screenshots

**4-Stage Precision Diagnostics**

<img src="docs/screenshots/main-ui.png" alt="GlicDoctor Main UI" width="880" />

**Sanitized Share Card (PNG & Markdown)**

<img src="docs/screenshots/share-card.png" alt="GlicDoctor Share Card" width="660" />

---

## Why Does Manual `Local State` Editing Still Fail?

Many community guides only suggest editing `Local State` or switching Chrome's UI language to `en-US`, which frequently fails or reverts after restart. Here is how Chrome (`glic`) actually evaluates regional eligibility across versions:

| Layer / Check | What Manual Guides Often Miss | What GlicDoctor Inspects & Fixes |
| --- | --- | --- |
| **`VariationsSeedV2` / `SafeSeedV2`** *(Chrome 155+)* | Zstd-compressed protobuf (`StoredSeedInfo`) storing `permanent_country_code` (field `7`). Chrome reads field `7` on startup and overwrites manual `Local State` edits. | Parses & patches Zstd protobuf country fields natively in Rust **while keeping the raw seed payload and cryptographic signature bytes intact**. |
| **`Local State` vs Session Cache** *(Chrome 158+)* | Changing `zh-CN` UI locale or chasing session `cn` cache once `is_glic_eligible` is already `true` creates false alarms. | Separates hard permanent locks from advisory session cache (`Chrome 158+` won't false-fail when unlocked; optional `cn` cleanup included). |
| **Background `chrome.exe` Processes** | Closing browser windows leaves Chrome running in the system tray, holding file locks and flushing stale memory back to disk. | Polls `chrome.exe` live, blocks unsafe writes while running, and offers a guided background quit helper. |
| **Proxy Split-Routing (`X-Country`)** | Extension-only proxies miss Chrome's native requests, or the exit node is flagged `X-Country: CN` by Google. | Probes Cloudflare trace exit IP/country, TUN/Virtual adapters, system proxy, Google `X-Country`, and 4 core Google endpoints. |
| **Profile & Account Region** | Managed `hosted_domain` restrictions, per-profile `glic.previously_not_allowed`, or Google Account Terms/Pay country set to CN/HK. | Audits every Chrome Profile's flags and links directly to `policies.google.com/terms` & `pay.google.com` verification. |

---

## Features

- **4-Stage Diagnostics (`中文 / EN`)**:
  1. `01 Proxy & Network` — System exit IP/country, TUN adapter & system proxy status, Google `X-Country`, and 4-endpoint latency strip
  2. `02 Local Region Locks` — Unified `Local State` + `VariationsSeedV2` inspection, optional legacy `cn` cache cleanup, and optional `en-US` UI toggle
  3. `03 Profiles & Account` — Per-profile unlock & block state, language list, Workspace check, and Google Account region links
  4. `04 Chrome Process` — Live `chrome.exe` count, User Data directory, and post-fix restart/launch actions
  - Expandable **Raw Keys** panel on each stage for power users and bug reports.
- **Snapshot Rollback**: Automatically creates `_glic_doctor_backup_YYYYMMDD_HHMMSS` before every patch, with one-click restore in the **Snapshots** modal.
- **Sanitized Share Card**: Automatically masks Windows usernames, local paths, and exit IPs when exporting PNG cards or Markdown reports for V2EX, Linux.do, X/Twitter, or GitHub Issues.

---

## Development & Build

### Prerequisites

- Node.js 20+ & `pnpm`
- Rust toolchain (`cargo`, `rustc`) + Tauri v2 Windows prerequisites (MSVC Build Tools & WebView2)

### Run Locally

```bash
pnpm install
pnpm tauri dev
```

### Run Tests & Build Portable Binary

```bash
pnpm build
cargo test --manifest-path src-tauri/Cargo.toml --lib
cargo build --manifest-path src-tauri/Cargo.toml --release --features custom-protocol
# Or bundle via Tauri CLI:
pnpm tauri build
```

---

## Privacy & Safety

- All file inspections, snapshot backups, and patches happen **100% locally** on your machine.
- Network diagnostics only query `cloudflare.com/cdn-cgi/trace` and standard Google domains (`gemini.google.com`, `clientservices.googleapis.com`, `accounts.google.com`, `policies.google.com`) to verify exit country and reachability.
- Exported Share Cards and Markdown reports mask usernames, local user paths, and exit IPs automatically.

## License

Released under the [MIT License](./LICENSE).
