# GlicDoctor

**Diagnose & safely fix Chrome "Ask Gemini" (`Gemini in Chrome` / `GLIC`) regional lockouts on Windows.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-1b1a18)](#)
[![Release](https://img.shields.io/github/v/release/SayHISayHI/GlicDoctor?color=e2471d&label=Download)](https://github.com/SayHISayHI/GlicDoctor/releases/latest)
[![Built With](https://img.shields.io/badge/Tauri%20v2-Rust%20%2B%20React-1b1a18)](#)
[![License: MIT](https://img.shields.io/badge/License-MIT-396e52)](#license)

> 网页版 `gemini.google.com` 可以正常打开，但 Chrome 右上角的 **Ask Gemini / 问问 Gemini** 按钮消失或提示 *"Gemini in Chrome isn't available"*？  
> **GlicDoctor** 帮你快速定位阻塞层级，并提供**自动快照备份、一键安全修复、随时回滚、脱敏诊断分享卡**。

---

## Download (Windows 10 / 11 x64)

- **Portable Executable**: [**Download `GlicDoctor-windows-x64.exe`**](https://github.com/SayHISayHI/GlicDoctor/releases/latest/download/GlicDoctor-windows-x64.exe) ([All Releases](https://github.com/SayHISayHI/GlicDoctor/releases))
- Single portable binary (~13 MB), no installer required.

> **Windows SmartScreen 提示说明**：因为开源个人小工具未购买商业代码签名证书，Windows 首次运行可能会弹出 *"Windows 已保护你的电脑"*。点击 **「更多信息 (More info)」 → 「仍要运行 (Run anyway)」** 即可，或者你也可以直接拉取本仓库源码自行编译。  
> **安全承诺**：GlicDoctor 启动仅执行**只读检测**；写入修复前会强制要求退出 Chrome 并自动生成完整时间戳快照。

---

## Screenshots

| 4-Stage Precision Diagnostics | Sanitized Share Card (PNG & Markdown) |
| --- | --- |
| ![GlicDoctor Main UI](docs/screenshots/main-ui.png) | ![GlicDoctor Share Card](docs/screenshots/share-card.png) |

---

## Why Does Manual `Local State` Editing Still Fail?

Many community guides only tell you to edit `Local State` or switch Chrome's language to `en-US`, which frequently fails or reverts on restart. Here is how Chrome (`glic`) actually checks regional eligibility across versions:

| Layer / Check | What Community Guides Often Miss | What GlicDoctor Inspects & Fixes |
| --- | --- | --- |
| **`VariationsSeedV2` / `SafeSeedV2`** *(Chrome 155+)* | Zstd-compressed protobuf (`StoredSeedInfo`) storing `permanent_country_code` (field `7`). Chrome reads field `7` on startup and overwrites your manual `Local State` edit. | Parses & patches Zstd protobuf country fields in Rust **while preserving raw seed payload & cryptographic signature intact**. |
| **`Local State` vs Session Cache** *(Chrome 158+)* | Changing `zh-CN` UI locale or chasing session `cn` cache when `is_glic_eligible` is already `true` causes false alarms. | Separates blocking permanent locks from advisory session cache (`Chrome 158+` won't false-fail when unlocked; optional `cn` cleanup available). |
| **Background `chrome.exe` Tray Processes** | Closing the browser window leaves background Chrome processes running, silently overwriting edited config files. | Polls `chrome.exe` live, blocks unsafe writes while running, and offers a guided background quit helper. |
| **Proxy Split-Routing (`X-Country`)** | Browser extensions miss native `clientservices.googleapis.com` requests, or the exit node is flagged `X-Country: CN` by Google. | Probes Cloudflare trace exit IP/country, TUN/Virtual adapters, system proxy, Google `X-Country`, and 4 key Google endpoints. |
| **Profile & Account Region** | Enterprise `hosted_domain`, per-profile `glic.previously_not_allowed`, or Google Account Terms/Pay country set to CN/HK. | Audits every Chrome Profile's flags and links directly to `policies.google.com/terms` & `pay.google.com` verification. |

---

## Features

- **4-Stage Diagnostics (`中文 / EN`)**:
  1. `01 Proxy & Network` — System exit IP/country, TUN adapter & system proxy status, Google `X-Country`, and 4-endpoint latency strip
  2. `02 Local Region Locks` — Unified `Local State` + `VariationsSeedV2` inspection, optional legacy `cn` cache cleanup, and optional `en-US` UI toggle
  3. `03 Profiles & Account` — Per-profile unlock & block state, language list, Workspace check, and Google Account region links
  4. `04 Chrome Process` — Live `chrome.exe` count, User Data directory, and post-fix restart/launch actions
  - Expandable **Raw Keys** panel on each stage for power users and GitHub issues.
- **Snapshot Rollback**: Automatically creates `_glic_doctor_backup_YYYYMMDD_HHMMSS` before every patch, with one-click restore in the **Snapshots** modal.
- **Sanitized Share Card**: Masks Windows usernames, local paths, and exit IPs automatically when exporting PNG cards or Markdown reports for V2EX, Linux.do, X/Twitter, or GitHub Issues.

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
