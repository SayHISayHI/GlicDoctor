# GlicDoctor

**Diagnose & safely fix Chrome "Ask Gemini" (`Gemini in Chrome` / `GLIC`) regional lockouts on Windows.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-1b1a18)](#)
[![Built With](https://img.shields.io/badge/Tauri%20v2-Rust%20%2B%20React-e2471d)](#)
[![License: MIT](https://img.shields.io/badge/License-MIT-396e52)](#license)

> 网页版 `gemini.google.com` 可以正常打开，但 Chrome 右上角的 **Ask Gemini / 问问 Gemini** 按钮不显示或点击提示 *"Gemini in Chrome isn't available"*？  
> **GlicDoctor** 帮你定位卡在哪一层，并提供**自动快照备份、一键安全修复、随时回滚、脱敏诊断分享卡**。

---

## Why Does "Ask Gemini" Fail Even With a Proxy?

Chrome's built-in Gemini assistant (internal codename `glic`) checks multiple layers beyond regular webpage proxying:

1. **Proxy & Network Routing**: Browser-extension-only proxies often miss Chrome's native requests. GlicDoctor probes your system exit IP/country (`Cloudflare trace`), TUN/virtual adapters, Windows system proxy, Google `Variations X-Country`, and reachability to key Google domains.
2. **Local Region Locks (`Local State` & `VariationsSeedV2`)**:
   - `Local State` stores permanent country locks (`variations_permanent_consistency_country`, `variations_safe_seed_permanent_consistency_country`).
   - On Chrome 155+, `VariationsSeedV2` / `VariationsSafeSeedV2` (Zstandard-compressed protobuf `StoredSeedInfo`) store `session_country_code` (field `6`) and `permanent_country_code` (field `7`), which can overwrite `Local State` on startup if locked to `cn`/`hk`.
   - *(On Chrome 158+, historical session `cn` cache or `zh-CN` UI locale alone no longer blocks Ask Gemini once permanent eligibility is unlocked; GlicDoctor reflects this accurately and lets you optionally clean legacy `cn` cache.)*
3. **Profile Eligibility & Google Account Region**: Per-profile `is_glic_eligible` in `Local State`, `glic.previously_not_allowed` in `Preferences`, Workspace `hosted_domain` restrictions, and server-side Google Account Terms/Pay country (`policies.google.com/terms`, `pay.google.com`).
4. **Chrome Process State**: Chrome keeps running in the background/system tray even after closing windows, locking files and flushing stale state back to disk. GlicDoctor polls `chrome.exe` processes live and provides a guided background quit helper before patching or restoring.

---

## Features

- **4-Stage Precision Diagnostics (`中文 / EN`)**:
  1. `01 Proxy & Network` — Exit country/IP, TUN adapter & system proxy detection, Google `X-Country`, and 4-endpoint latency bar
  2. `02 Local Region Locks` — Unified `Local State` + `VariationsSeedV2` inspection, optional legacy `cn` cache cleanup, and optional `en-US` UI toggle
  3. `03 Profiles & Account` — Per-profile unlock & block state, language list, Workspace check, and direct account region verification links
  4. `04 Chrome Process` — Live `chrome.exe` count, User Data directory, and guided post-fix restart/launch actions
  - Expandable **Raw Technical Keys** panel on each stage for power users and bug reports.
- **Safe One-Click Repair & Snapshot Rollback**:
  - Refuses file writes while `chrome.exe` is running
  - Automatically creates timestamped snapshots (`_glic_doctor_backup_YYYYMMDD_HHMMSS`) before every modification
  - Rewrites `VariationsSeedV2` country metadata while preserving raw `seed` payload bytes and cryptographic signature intact
  - Restore any snapshot in one click from the **Snapshots** dialog
- **Sanitized Share Card**:
  - Automatically masks Windows usernames, local paths, and exit IP addresses
  - Exports a clean PNG diagnostic card or Markdown summary ready for V2EX, Linux.do, X/Twitter, or GitHub Issues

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
