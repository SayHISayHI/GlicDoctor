# GlicDoctor

**在 Windows 上一键诊断并安全修复 Chrome「问问 Gemini」（`Gemini in Chrome` / `GLIC`）地区限制问题。**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-1b1a18)](#)
[![Release](https://img.shields.io/github/v/release/SayHISayHI/GlicDoctor?color=e2471d&label=%E4%B8%8B%E8%BD%BD%E6%9C%80%E6%96%B0%E7%89%88)](https://github.com/SayHISayHI/GlicDoctor/releases/latest)
[![Built With](https://img.shields.io/badge/Tauri%20v2-Rust%20%2B%20React-1b1a18)](#)
[![License: MIT](https://img.shields.io/badge/License-MIT-396e52)](#%E5%BC%80%E6%BA%90%E5%8D%8F%E8%AE%AE)

简体中文 | [English](./README.en.md)

> 网页版 `gemini.google.com` 可以正常打开，但 Chrome 右上角的 **问问 Gemini（Ask Gemini）** 按钮消失，或点击提示 *"Gemini in Chrome isn't available"*？  
> **GlicDoctor** 帮你快速定位阻塞在哪一层，并提供**自动快照备份、一键安全修复、随时回滚、脱敏诊断分享卡**。

---

## 下载使用（Windows 10 / 11 x64）

- **便携单文件版**：[**点击下载 `GlicDoctor-windows-x64.exe`**](https://github.com/SayHISayHI/GlicDoctor/releases/latest/download/GlicDoctor-windows-x64.exe)（[查看全部版本](https://github.com/SayHISayHI/GlicDoctor/releases)）
- 约 13 MB 单文件绿色版，无需安装，双击即可运行。

> **Windows SmartScreen 提示说明**：由于个人开源小工具未购买商业代码签名证书，Windows 首次打开可能会弹出 *"Windows 已保护你的电脑"*。点击 **「更多信息」 → 「仍要运行」** 即可（也可拉取本仓库源码自行编译）。  
> **安全机制说明**：启动时仅执行**只读检测**；需要写入修复时，必须等待 Chrome 彻底退出后才会修改文件，并在修改前自动保存完整时间戳快照。

---

## 界面预览

**4 关精准诊断面板**

<img src="docs/screenshots/main-ui.png" alt="GlicDoctor 主界面" width="880" />

**脱敏分享诊断卡（支持导出 PNG 与 Markdown）**

<img src="docs/screenshots/share-card.png" alt="GlicDoctor 分享诊断卡" width="660" />

---

## 为什么手动修改 `Local State` 还是经常失效？

网上不少教程只教你改 `Local State` 里的国家码，或者把 Chrome 界面语言硬切为英文，实际经常改完不生效甚至重启后被改回。Chrome（`glic`）跨版本完整的地区校验机制如下：

| 检查层 / 机制 | 常见手动教程容易踩的坑 | GlicDoctor 的检测与处理方式 |
| --- | --- | --- |
| **`VariationsSeedV2` / `SafeSeedV2`** *(Chrome 155+)* | 使用 Zstd 压缩的 Protobuf（`StoredSeedInfo`）存储 `permanent_country_code`（field `7`）。Chrome 启动时会读取 field `7` 并覆盖 `Local State`，导致只改 JSON 白忙一场。 | 使用 Rust 原生解析并改写 Zstd Protobuf 国家字段，**同时完整保留原始 `seed` 载荷与加密签名字节不被破坏**。 |
| **`Local State` 永久锁与会话缓存** *(Chrome 158+)* | 新版 Chrome 只要永久地区锁与 Profile 资格已解锁，历史会话字段 `cn` 或 `zh-CN` 中文界面并不会阻止使用，盲目改英语或盯死会话缓存容易误判。 | 清晰区分**阻塞性永久锁**与**参考级会话缓存**（不会误报阻塞，同时提供按需清理历史 `cn` 缓存选项）。 |
| **Chrome 后台托盘驻留进程** | 关掉浏览器窗口后 `chrome.exe` 仍在后台托盘运行，文件被占用或退出时内存状态回写硬盘，覆盖刚改的配置。 | 实时轮询 `chrome.exe` 进程数，运行期间锁定危险写入，并提供一键安全结束 Chrome 后台引导。 |
| **代理分流与 Google `X-Country`** | 仅装浏览器代理扩展会漏掉 Chrome 原生请求，或出口节点已被 Google 标记为 `X-Country: CN`。 | 同时检测 Cloudflare 出口 IP/地区、TUN 虚拟网卡、系统代理、Google `X-Country` 及 4 个核心服务端点延迟。 |
| **Profile 资格与 Google 账号归属** | 企业托管域（`hosted_domain`）限制、单个 Profile 的 `glic.previously_not_allowed` 拦截标记，或 Google 账号本身条款/付款国家仍是中国大陆或香港。 | 逐一检查全部 Chrome Profile 资格与拦截标记，并提供 `policies.google.com/terms` 与 `pay.google.com` 核验直达。 |

---

## 核心功能

- **4 关诊断模型（支持中 / 英文界面即时切换）**：
  1. `01 代理与网络通道` — 系统出口地区与掩码 IP、TUN / 系统代理状态、Google `X-Country` 分流判断，以及 4 通道延迟读数条
  2. `02 本地地区锁` — 聚合检测 `Local State` 与 `VariationsSeedV2` 底层种子，提供可选历史 `cn` 缓存清理与可选 `en-US` 语言切换
  3. `03 Profile 与账号资格` — 展示所有 Chrome 配置的解锁与拦截状态、语言列表、企业托管域检测及 Google 账号归属核验入口
  4. `04 Chrome 运行状态` — 实时检测 `chrome.exe` 进程数、User Data 目录，并提供重启生效指引或一键启动验证
  - 每一关底部均支持按需展开 **`原始键值`**，方便极客排查或附在 Issue 中。
- **一键安全修复与快照回滚**：
  - 检测到 `chrome.exe` 运行时拒绝写入，杜绝配置损坏或标签页丢失
  - 每次写入前自动生成 `_glic_doctor_backup_YYYYMMDD_HHMMSS` 时间戳备份
  - 可在顶部「快照」弹窗中随时一键无损还原任意历史快照
- **脱敏诊断分享卡**：
  - 导出 PNG 仪器卡片与 Markdown 诊断报告时，自动掩码隐藏本机用户名、用户路径与出口 IP 后两段，方便直接发往 V2EX、Linux.do、X 或 GitHub Issues 求助讨论。

---

## 本地开发与自行构建

### 环境依赖

- Node.js 20+ 与 `pnpm`
- Rust 工具链（`cargo`、`rustc`）及 Tauri v2 Windows 编译环境（MSVC Build Tools 与 WebView2）

### 启动开发模式

```bash
pnpm install
pnpm tauri dev
```

### 运行单元测试并打包便携 `.exe`

```bash
pnpm build
cargo test --manifest-path src-tauri/Cargo.toml --lib
cargo build --manifest-path src-tauri/Cargo.toml --release --features custom-protocol
# 或直接使用 Tauri CLI 打包：
pnpm tauri build
```

---

## 隐私与安全声明

- 所有配置读取、快照备份与写入修复均在**本地离线完成**。
- 网络检测仅请求 `cloudflare.com/cdn-cgi/trace` 与 Google 标准服务域名（`gemini.google.com`、`clientservices.googleapis.com`、`accounts.google.com`、`policies.google.com`）用于判断连通性与出口地区。
- 导出的分享卡与 Markdown 报告会自动对本机用户名、磁盘路径与出口 IP 进行脱敏处理。

## 开源协议

本项目基于 [MIT License](./LICENSE) 开源。
