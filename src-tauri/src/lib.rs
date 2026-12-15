mod backups;
mod chrome_paths;
mod local_state;
mod models;
mod network;
mod preferences;
mod process;
mod seed_v2;

use backups::{create_backup, list_backups, restore_from_backup};
use chrome_paths::{
    detect_chrome_user_data_dir, is_country_blocked, is_country_supported,
};
use chrono::Local;
use local_state::{inspect_local_state, patch_local_state_file};
use models::{
    BackupEntry, CheckStatus, ChromeProcessState, DetailRow, DiagnosticCheck, DiagnosticsReport,
    FixResult, ProfileReport,
};
use network::run_network_probe;
use preferences::{inspect_preferences, patch_preferences_file};
use process::{
    check_chrome_processes, force_close_chrome_processes, inspect_windows_environment,
    launch_chrome_with_country_override, open_url_in_browser,
};
use seed_v2::{inspect_seed_bytes, patch_seed_file};
use serde_json::Value;
use std::path::PathBuf;

fn os_label() -> String {
    format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH)
}

fn eval_country_status(code: Option<&str>) -> CheckStatus {
    match code {
        Some(c) if is_country_supported(c) => CheckStatus::Pass,
        Some(c) if is_country_blocked(c) => CheckStatus::Fail,
        Some(_) => CheckStatus::Warn,
        None => CheckStatus::Info,
    }
}

fn eval_advisory_country_status(code: Option<&str>) -> CheckStatus {
    match code {
        Some(c) if is_country_supported(c) => CheckStatus::Pass,
        Some(_) | None => CheckStatus::Info,
    }
}

fn is_advisory_cn_or_blocked(code: Option<&str>) -> bool {
    matches!(code, Some(c) if is_country_blocked(c))
}

fn eval_locale_status(locale: Option<&str>) -> CheckStatus {
    match locale {
        Some(l) if !l.trim().is_empty() => CheckStatus::Pass,
        None => CheckStatus::Info,
        _ => CheckStatus::Info,
    }
}

#[tauri::command]
async fn run_diagnostics() -> Result<DiagnosticsReport, String> {
    let generated_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let proc_state = check_chrome_processes();
    let win_env = inspect_windows_environment();
    let user_data_opt = detect_chrome_user_data_dir();
    let network = run_network_probe(&win_env).await;

    let mut checks: Vec<DiagnosticCheck> = Vec::new();
    let mut profiles: Vec<ProfileReport> = Vec::new();
    let mut chrome_version: Option<String> = None;
    let mut app_locale: Option<String> = None;
    let mut backups: Vec<BackupEntry> = Vec::new();
    let mut fixable_issues = 0usize;
    let mut has_cn_cache = false;

    // 1. Process & Installation Check
    let proc_status = if user_data_opt.is_none() {
        CheckStatus::Fail
    } else if proc_state.running {
        CheckStatus::Warn
    } else {
        CheckStatus::Pass
    };

    let mut proc_rows = vec![DetailRow {
        key: "chrome.exe".to_string(),
        value: if proc_state.running {
            format!("Running ({} processes)", proc_state.count)
        } else {
            "Stopped (0 processes)".to_string()
        },
        expected: Some("Stopped before repair".to_string()),
        status: if proc_state.running {
            CheckStatus::Warn
        } else {
            CheckStatus::Pass
        },
    }];
    proc_rows.push(DetailRow {
        key: "User Data".to_string(),
        value: user_data_opt
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "Not found".to_string()),
        expected: Some("Existing Chrome User Data folder".to_string()),
        status: if user_data_opt.is_some() {
            CheckStatus::Pass
        } else {
            CheckStatus::Fail
        },
    });

    if !win_env.managed_policies_found.is_empty() {
        proc_rows.push(DetailRow {
            key: "Enterprise Policies".to_string(),
            value: win_env.managed_policies_found.join("; "),
            expected: Some("No AI/Gemini restrictions".to_string()),
            status: CheckStatus::Warn,
        });
    }

    checks.push(DiagnosticCheck {
        id: "process_install".to_string(),
        layer: "layer1".to_string(),
        title_zh: "Chrome 安装与运行进程".to_string(),
        title_en: "Chrome Installation & Process".to_string(),
        status: proc_status,
        summary_zh: if user_data_opt.is_none() {
            "未检测到 Chrome User Data 目录".to_string()
        } else if proc_state.running {
            format!(
                "检测到 {} 个 Chrome 进程正在运行，只读体检已完成；执行修复前需先退出 Chrome",
                proc_state.count
            )
        } else {
            "Chrome 已完全退出，可安全执行检测与修复".to_string()
        },
        summary_en: if user_data_opt.is_none() {
            "Chrome User Data directory not found".to_string()
        } else if proc_state.running {
            format!(
                "{} Chrome processes running; read-only scan complete, close Chrome before repairing",
                proc_state.count
            )
        } else {
            "Chrome is fully closed and ready for safe patching".to_string()
        },
        detail_rows: proc_rows,
        fixable: false,
    });

    if let Some(user_data_dir) = &user_data_opt {
        backups = list_backups(user_data_dir);

        // 2. Local State Check
        let ls_path = user_data_dir.join("Local State");
        if let Ok(raw) = std::fs::read_to_string(&ls_path) {
            if let Ok(ls_val) = serde_json::from_str::<Value>(&raw) {
                let summary = inspect_local_state(&ls_val);
                chrome_version = summary.chrome_version.clone();
                app_locale = summary.app_locale.clone();

                let mut ls_rows = Vec::new();
                let vc_status = eval_advisory_country_status(summary.variations_country.as_deref());
                let vp_status = eval_advisory_country_status(summary.permanent_consistency_country.as_deref());
                let ssp_status = eval_advisory_country_status(summary.safe_seed_permanent_country.as_deref());
                let sss_status = eval_advisory_country_status(summary.safe_seed_session_country.as_deref());

                if is_advisory_cn_or_blocked(summary.variations_country.as_deref())
                    || is_advisory_cn_or_blocked(summary.permanent_consistency_country.as_deref())
                    || is_advisory_cn_or_blocked(summary.safe_seed_permanent_country.as_deref())
                    || is_advisory_cn_or_blocked(summary.safe_seed_session_country.as_deref())
                {
                    has_cn_cache = true;
                }

                ls_rows.push(DetailRow {
                    key: "variations_country (session)".to_string(),
                    value: summary
                        .variations_country
                        .clone()
                        .unwrap_or_else(|| "unset".to_string()),
                    expected: Some("Advisory (us if resetting)".to_string()),
                    status: vc_status,
                });
                ls_rows.push(DetailRow {
                    key: "variations_permanent_consistency_country".to_string(),
                    value: summary
                        .permanent_consistency_country
                        .clone()
                        .unwrap_or_else(|| "unset".to_string()),
                    expected: Some("Advisory (does not block unlocked Chrome 158+)".to_string()),
                    status: vp_status,
                });
                ls_rows.push(DetailRow {
                    key: "safe_seed_permanent_country".to_string(),
                    value: summary
                        .safe_seed_permanent_country
                        .clone()
                        .unwrap_or_else(|| "unset".to_string()),
                    expected: Some("Advisory".to_string()),
                    status: ssp_status,
                });
                ls_rows.push(DetailRow {
                    key: "safe_seed_session_country (session)".to_string(),
                    value: summary
                        .safe_seed_session_country
                        .clone()
                        .unwrap_or_else(|| "unset".to_string()),
                    expected: Some("Advisory".to_string()),
                    status: sss_status,
                });
                ls_rows.push(DetailRow {
                    key: "glic.launcher_enabled".to_string(),
                    value: summary
                        .launcher_enabled
                        .map(|b| b.to_string())
                        .unwrap_or_else(|| "unset".to_string()),
                    expected: Some("true".to_string()),
                    status: match summary.launcher_enabled {
                        Some(true) => CheckStatus::Pass,
                        Some(false) => CheckStatus::Fail,
                        None => CheckStatus::Info,
                    },
                });
                ls_rows.push(DetailRow {
                    key: "intl.app_locale".to_string(),
                    value: summary
                        .app_locale
                        .clone()
                        .unwrap_or_else(|| "System Default".to_string()),
                    expected: Some("Any (zh-CN / en-US / System Default)".to_string()),
                    status: eval_locale_status(summary.app_locale.as_deref()),
                });

                let ls_failed = summary.launcher_enabled == Some(false);
                if ls_failed {
                    fixable_issues += 1;
                }

                checks.push(DiagnosticCheck {
                    id: "local_state".to_string(),
                    layer: "layer2".to_string(),
                    title_zh: "Local State 地区缓存".to_string(),
                    title_en: "Local State Region Cache".to_string(),
                    status: if ls_failed {
                        CheckStatus::Fail
                    } else {
                        CheckStatus::Pass
                    },
                    summary_zh: if ls_failed {
                        "glic.launcher_enabled 被显式关闭，需开启后才能显示入口".to_string()
                    } else if has_cn_cache {
                        "存在历史地区缓存 cn（新版 Chrome 只要 Profile 资格已解锁即可正常使用，仅作参考）".to_string()
                    } else {
                        "Local State 地区缓存与入口开关均正常".to_string()
                    },
                    summary_en: if ls_failed {
                        "glic.launcher_enabled is explicitly false and hides the Ask Gemini button".to_string()
                    } else if has_cn_cache {
                        "Historical cn cache present (does not block Chrome 158+ when Profile eligibility is unlocked)".to_string()
                    } else {
                        "Local State cache and launcher flag are healthy".to_string()
                    },
                    detail_rows: ls_rows,
                    fixable: ls_failed,
                });

                // Build Profile Reports
                for (dir_name, display_name, is_glic_eligible, hosted_domain) in
                    summary.profile_cache
                {
                    let pref_path = user_data_dir.join(&dir_name).join("Preferences");
                    let pref_summary = std::fs::read_to_string(&pref_path)
                        .ok()
                        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                        .map(|v| inspect_preferences(&v));

                    let prev_not_allowed = pref_summary
                        .as_ref()
                        .and_then(|p| p.previously_not_allowed);
                    let last_ready_state =
                        pref_summary.as_ref().and_then(|p| p.last_ready_state);
                    let languages = pref_summary
                        .as_ref()
                        .map(|p| p.languages.clone())
                        .unwrap_or_else(|| "unknown".to_string());
                    let country_id = pref_summary.as_ref().and_then(|p| p.country_id);
                    let country_label = pref_summary.as_ref().and_then(|p| p.country_label.clone());
                    let country_at_install_label = pref_summary
                        .as_ref()
                        .and_then(|p| p.country_at_install_label.clone());
                    let has_account = pref_summary.as_ref().map(|p| p.has_account).unwrap_or(false);

                    let blocked_by_flag =
                        is_glic_eligible == Some(false) || prev_not_allowed == Some(true);
                    let is_managed = hosted_domain
                        .as_deref()
                        .map(|h| !h.is_empty() && h != "NO_HOSTED_DOMAIN")
                        .unwrap_or(false);

                    let p_status = if blocked_by_flag {
                        CheckStatus::Fail
                    } else if is_managed {
                        CheckStatus::Warn
                    } else {
                        CheckStatus::Pass
                    };

                    profiles.push(ProfileReport {
                        dir_name,
                        display_name,
                        is_glic_eligible,
                        previously_not_allowed: prev_not_allowed,
                        last_ready_state,
                        hosted_domain,
                        languages,
                        country_id,
                        country_label,
                        country_at_install_label,
                        has_account,
                        status: p_status,
                    });
                }
            }
        }

        // 3. VariationsSeedV2 & VariationsSafeSeedV2 Check (advisory on Chrome 158+)
        let mut seed_rows = Vec::new();
        let mut seed_has_cn = false;
        for fname in ["VariationsSeedV2", "VariationsSafeSeedV2"] {
            let spath = user_data_dir.join(fname);
            if let Ok(raw) = std::fs::read(&spath) {
                match inspect_seed_bytes(&raw) {
                    Ok(info) => {
                        if is_advisory_cn_or_blocked(info.session_country.as_deref())
                            || is_advisory_cn_or_blocked(info.permanent_country.as_deref())
                        {
                            seed_has_cn = true;
                            has_cn_cache = true;
                        }
                        let s_st = eval_advisory_country_status(info.session_country.as_deref());
                        let p_st = eval_advisory_country_status(info.permanent_country.as_deref());
                        seed_rows.push(DetailRow {
                            key: format!("{fname}.session"),
                            value: info
                                .session_country
                                .unwrap_or_else(|| "unset".to_string()),
                            expected: Some("Advisory".to_string()),
                            status: s_st,
                        });
                        seed_rows.push(DetailRow {
                            key: format!("{fname}.permanent"),
                            value: info
                                .permanent_country
                                .unwrap_or_else(|| "unset".to_string()),
                            expected: Some("Advisory".to_string()),
                            status: p_st,
                        });
                    }
                    Err(err) => {
                        seed_rows.push(DetailRow {
                            key: fname.to_string(),
                            value: err,
                            expected: None,
                            status: CheckStatus::Warn,
                        });
                    }
                }
            }
        }

        if !seed_rows.is_empty() {
            checks.push(DiagnosticCheck {
                id: "seed_v2".to_string(),
                layer: "layer2".to_string(),
                title_zh: "VariationsSeedV2 底层种子文件".to_string(),
                title_en: "VariationsSeedV2 Binary Seeds".to_string(),
                status: CheckStatus::Pass,
                summary_zh: if seed_has_cn {
                    "V2 种子文件存有历史地区字段 cn（不影响 Chrome 158+ 已解锁使用；修复时可一并洗白为 us）".to_string()
                } else {
                    "V2 种子文件地区元数据已处于支持地区".to_string()
                },
                summary_en: if seed_has_cn {
                    "Binary V2 seeds contain historical cn metadata (does not block unlocked Chrome 158+; reset to us during repair)".to_string()
                } else {
                    "V2 seed country metadata is in a supported region".to_string()
                },
                detail_rows: seed_rows,
                fixable: false,
            });
        }

        // 4. Profile Eligibility Summary Check
        let profile_fail_count = profiles
            .iter()
            .filter(|p| p.status == CheckStatus::Fail)
            .count();
        if profile_fail_count > 0 {
            fixable_issues += 1;
        }
        let profile_rows: Vec<DetailRow> = profiles
            .iter()
            .map(|p| DetailRow {
                key: format!("{} ({})", p.dir_name, p.display_name),
                value: format!(
                    "eligible={} | prev_not_allowed={} | lang={}",
                    p.is_glic_eligible
                        .map(|b| b.to_string())
                        .unwrap_or_else(|| "?".to_string()),
                    p.previously_not_allowed
                        .map(|b| b.to_string())
                        .unwrap_or_else(|| "?".to_string()),
                    p.languages
                ),
                expected: Some("eligible=true, prev_not_allowed=false".to_string()),
                status: p.status,
            })
            .collect();

        checks.push(DiagnosticCheck {
            id: "profiles".to_string(),
            layer: "layer3".to_string(),
            title_zh: "Profile 资格与拦截标记".to_string(),
            title_en: "Profile Eligibility & Flags".to_string(),
            status: if profile_fail_count > 0 {
                CheckStatus::Fail
            } else if profiles.iter().any(|p| p.status == CheckStatus::Warn) {
                CheckStatus::Warn
            } else {
                CheckStatus::Pass
            },
            summary_zh: if profile_fail_count > 0 {
                format!("{profile_fail_count} 个配置文件存在资格禁用或 previously_not_allowed=true 拦截标记")
            } else {
                "所有配置文件的本地 GLIC 资格状态均已就绪".to_string()
            },
            summary_en: if profile_fail_count > 0 {
                format!("{profile_fail_count} profile(s) are blocked by is_glic_eligible=false or previously_not_allowed=true")
            } else {
                "All profiles have local GLIC eligibility enabled".to_string()
            },
            detail_rows: profile_rows,
            fixable: profile_fail_count > 0,
        });
    }

    // 5. Network & Proxy Exit Check
    let exit_status = eval_country_status(network.exit_country.as_deref());
    let x_country_row_status = eval_advisory_country_status(network.variations_x_country.as_deref());
    let reachable_count = network.endpoints.iter().filter(|e| e.reachable).count();
    let net_status = if exit_status == CheckStatus::Fail || reachable_count < 3 {
        CheckStatus::Fail
    } else if exit_status == CheckStatus::Warn || network.exit_country.is_none() {
        CheckStatus::Warn
    } else {
        CheckStatus::Pass
    };

    let mut net_rows = vec![
        DetailRow {
            key: "Exit Region (Cloudflare)".to_string(),
            value: format!(
                "{} ({})",
                network.exit_country.as_deref().unwrap_or("Unknown"),
                network.exit_ip_masked.as_deref().unwrap_or("no response")
            ),
            expected: Some("US / JP / SG / GB etc. (non-CN/HK)".to_string()),
            status: exit_status,
        },
        DetailRow {
            key: "Google Variations (X-Country)".to_string(),
            value: network
                .variations_x_country
                .clone()
                .unwrap_or_else(|| "No X-Country header".to_string()),
            expected: Some("Info only (CN does not block unlocked Gemini)".to_string()),
            status: x_country_row_status,
        },
    ];
    if let Some(tun) = network.tun_detected {
        net_rows.push(DetailRow {
            key: "TUN / Virtual Adapter".to_string(),
            value: if tun {
                format!(
                    "Detected ({})",
                    network
                        .tun_adapter_name
                        .as_deref()
                        .unwrap_or("TUN interface")
                )
            } else {
                "Not detected".to_string()
            },
            expected: Some("TUN or System Proxy enabled".to_string()),
            status: if tun || network.proxy_enabled == Some(true) {
                CheckStatus::Pass
            } else {
                CheckStatus::Warn
            },
        });
    }
    if let Some(px) = network.proxy_enabled {
        net_rows.push(DetailRow {
            key: "Windows System Proxy".to_string(),
            value: if px {
                format!(
                    "Enabled ({})",
                    network.proxy_server.as_deref().unwrap_or("configured")
                )
            } else {
                "Disabled".to_string()
            },
            expected: None,
            status: CheckStatus::Info,
        });
    }
    for ep in &network.endpoints {
        net_rows.push(DetailRow {
            key: ep.name.clone(),
            value: if ep.reachable {
                format!(
                    "HTTP {} ({} ms)",
                    ep.status_code.unwrap_or(200),
                    ep.latency_ms.unwrap_or(0)
                )
            } else {
                "Unreachable / Timeout".to_string()
            },
            expected: Some("Reachable".to_string()),
            status: if ep.reachable {
                CheckStatus::Pass
            } else {
                CheckStatus::Fail
            },
        });
    }

    checks.push(DiagnosticCheck {
        id: "network".to_string(),
        layer: "layer4".to_string(),
        title_zh: "代理模式、出口地区与 Google 连通性".to_string(),
        title_en: "Proxy Routing, Exit Country & Google Reachability".to_string(),
        status: net_status,
        summary_zh: match (&network.exit_country, &network.variations_x_country, net_status) {
            (Some(c), Some(xc), CheckStatus::Pass) if is_country_blocked(xc) => {
                format!("当前系统出口位于 {c}，Google 服务可达（Variations 返回 X-Country: {xc}，仅影响会话字段，不影响已解锁使用）")
            }
            (Some(c), Some(xc), CheckStatus::Pass) => {
                format!("系统出口位于 {c}，Google Variations 返回 X-Country: {xc}，关键服务均可达")
            }
            (Some(c), None, CheckStatus::Pass) => {
                format!("当前系统出口位于 {c}，Google 关键服务均可达")
            }
            (Some(c), _, _) => {
                format!("当前出口位于 {c} 或部分 Google 服务不可达，需切换至美国/日本/新加坡等支持节点")
            }
            (None, _, _) => "无法探测当前出口 IP，请检查代理或网络连接".to_string(),
        },
        summary_en: match (&network.exit_country, &network.variations_x_country, net_status) {
            (Some(c), Some(xc), CheckStatus::Pass) if is_country_blocked(xc) => {
                format!("System exit is {c} and Google services are reachable (Variations X-Country is {xc}; does not block unlocked usage)")
            }
            (Some(c), Some(xc), CheckStatus::Pass) => {
                format!("Exit is {c}, Google Variations X-Country is {xc}, and all endpoints are reachable")
            }
            (Some(c), None, CheckStatus::Pass) => {
                format!("System exit region is {c} and key Google endpoints are reachable")
            }
            (Some(c), _, _) => {
                format!("Exit region {c} or endpoint reachability failed; switch to a supported node (e.g. US/JP/SG)")
            }
            (None, _, _) => "Unable to determine exit IP; verify proxy connectivity".to_string(),
        },
        detail_rows: net_rows,
        fixable: false,
    });

    // If no repair is required, a running Chrome browser is normal (not a warning)
    if fixable_issues == 0 && proc_state.running && user_data_opt.is_some() {
        if let Some(proc_chk) = checks.iter_mut().find(|c| c.id == "process_install") {
            proc_chk.status = CheckStatus::Pass;
            proc_chk.summary_zh = format!(
                "Chrome 正在运行（{} 个进程）；当前本地环境已就绪，无需修改文件",
                proc_state.count
            );
            proc_chk.summary_en = format!(
                "Chrome is running ({} processes); environment is ready, no file patches required",
                proc_state.count
            );
            if let Some(row) = proc_chk.detail_rows.iter_mut().find(|r| r.key == "chrome.exe") {
                row.status = CheckStatus::Info;
            }
        }
    }

    // Overall verdict
    let has_fail = checks.iter().any(|c| c.status == CheckStatus::Fail);
    let has_warn = checks.iter().any(|c| c.status == CheckStatus::Warn);
    let overall_status = if has_fail {
        CheckStatus::Fail
    } else if has_warn {
        CheckStatus::Warn
    } else {
        CheckStatus::Pass
    };

    let (blocking_reason_zh, blocking_reason_en) = if user_data_opt.is_none() {
        (
            "未检测到本地 Chrome User Data 目录，请先安装或运行一次 Chrome。".to_string(),
            "Chrome User Data directory was not found on this machine.".to_string(),
        )
    } else if fixable_issues > 0 && net_status == CheckStatus::Pass {
        (
            format!("发现 {fixable_issues} 项本地配置阻塞，网络出口正常；关闭 Chrome 后可一键安全修复。"),
            format!("{fixable_issues} local configuration issue(s) blocking Ask Gemini while network exit is healthy. Ready for one-click repair."),
        )
    } else if fixable_issues > 0 {
        (
            format!("发现 {fixable_issues} 项本地配置阻塞，且当前网络出口/连通性存在风险；请先检查代理节点再执行修复。"),
            format!("{fixable_issues} local issue(s) found and network exit/reachability needs attention."),
        )
    } else if net_status != CheckStatus::Pass {
        (
            "本地 Chrome 配置已就绪，但当前网络出口地区或 Google 连通性异常。".to_string(),
            "Local Chrome configuration looks ready, but exit region or Google connectivity needs attention.".to_string(),
        )
    } else {
        (
            "本地配置、Profile 资格与网络通道均已就绪，可直接使用问问 Gemini。".to_string(),
            "Local configuration, profile eligibility, and proxy routing are ready for Ask Gemini.".to_string(),
        )
    };

    Ok(DiagnosticsReport {
        generated_at,
        os_label: os_label(),
        chrome_running: proc_state.running,
        chrome_process_count: proc_state.count,
        chrome_version,
        user_data_dir: user_data_opt.map(|p| p.to_string_lossy().to_string()),
        app_locale,
        overall_status,
        fixable_issues_count: fixable_issues,
        has_cn_cache,
        blocking_reason_zh,
        blocking_reason_en,
        checks,
        profiles,
        network,
        backups,
    })
}

#[tauri::command]
fn check_chrome_running() -> ChromeProcessState {
    check_chrome_processes()
}

#[tauri::command]
fn apply_fix(set_en_us_locale: Option<bool>) -> Result<FixResult, String> {
    let proc_state = check_chrome_processes();
    if proc_state.running {
        return Ok(FixResult {
            success: false,
            message_zh: format!(
                "检测到仍有 {} 个 Chrome 进程正在运行。请先完全退出 Chrome（包括右下角托盘图标），否则修改会被自动覆盖。",
                proc_state.count
            ),
            message_en: format!(
                "{} Chrome process(es) are still running. Fully quit Chrome before applying fixes.",
                proc_state.count
            ),
            backup_id: None,
            modified_files: Vec::new(),
        });
    }

    let user_data_dir = detect_chrome_user_data_dir()
        .ok_or_else(|| "Chrome User Data directory not found".to_string())?;

    let (backup_id, _) = create_backup(&user_data_dir)?;
    let mut modified_files = Vec::new();

    let ls_path = user_data_dir.join("Local State");
    if ls_path.exists()
        && patch_local_state_file(&ls_path, "us", set_en_us_locale.unwrap_or(true))?
    {
        modified_files.push("Local State".to_string());
    }

    for fname in ["VariationsSeedV2", "VariationsSafeSeedV2"] {
        let spath = user_data_dir.join(fname);
        if spath.exists() && patch_seed_file(&spath, "us")? {
            modified_files.push(fname.to_string());
        }
    }

    if let Ok(entries) = std::fs::read_dir(&user_data_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name == "Default" || name.starts_with("Profile ") {
                let pref_path = entry.path().join("Preferences");
                if pref_path.exists() && patch_preferences_file(&pref_path)? {
                    modified_files.push(format!("{name}/Preferences"));
                }
            }
        }
    }

    Ok(FixResult {
        success: true,
        message_zh: if modified_files.is_empty() {
            "所有本地文件已是最新修复状态，无需额外写入（已保留备份快照）。".to_string()
        } else {
            format!(
                "修复完成！已自动备份至 {backup_id}，并更新 {} 个配置文件。",
                modified_files.len()
            )
        },
        message_en: if modified_files.is_empty() {
            "All local files are already patched; backup snapshot saved.".to_string()
        } else {
            format!(
                "Patched {} file(s) successfully! Backup saved to {backup_id}.",
                modified_files.len()
            )
        },
        backup_id: Some(backup_id),
        modified_files,
    })
}

#[tauri::command]
fn restore_backup(backup_id: String) -> Result<FixResult, String> {
    let proc_state = check_chrome_processes();
    if proc_state.running {
        return Ok(FixResult {
            success: false,
            message_zh: "请先完全退出 Chrome，再执行备份还原。".to_string(),
            message_en: "Please close Chrome completely before restoring a backup.".to_string(),
            backup_id: None,
            modified_files: Vec::new(),
        });
    }

    let user_data_dir = detect_chrome_user_data_dir()
        .ok_or_else(|| "Chrome User Data directory not found".to_string())?;
    let restored = restore_from_backup(&user_data_dir, &backup_id)?;

    Ok(FixResult {
        success: true,
        message_zh: format!("已从备份 {backup_id} 还原 {} 个文件。", restored.len()),
        message_en: format!("Restored {} file(s) from {backup_id}.", restored.len()),
        backup_id: Some(backup_id),
        modified_files: restored,
    })
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    open_url_in_browser(&url)
}

#[tauri::command]
fn launch_chrome_override() -> Result<(), String> {
    launch_chrome_with_country_override()
}

#[tauri::command]
fn force_close_chrome() -> Result<ChromeProcessState, String> {
    force_close_chrome_processes()
}

#[tauri::command]
fn save_export_file(filename: String, content_base64: String) -> Result<String, String> {
    if filename.contains("..") || filename.contains('/') || filename.contains('\\') {
        return Err("Invalid filename".to_string());
    }
    let bytes = decode_base64(&content_base64)?;

    let out_dir: PathBuf = {
        #[cfg(target_os = "windows")]
        {
            std::env::var_os("USERPROFILE")
                .map(|h| PathBuf::from(h).join("Downloads"))
                .filter(|p| p.exists())
                .unwrap_or_else(std::env::temp_dir)
        }
        #[cfg(not(target_os = "windows"))]
        {
            std::env::var_os("HOME")
                .map(|h| PathBuf::from(h).join("Downloads"))
                .filter(|p| p.exists())
                .unwrap_or_else(std::env::temp_dir)
        }
    };

    let out_path = out_dir.join(&filename);
    std::fs::write(&out_path, bytes)
        .map_err(|e| format!("Failed to save export file: {e}"))?;
    Ok(out_path.to_string_lossy().to_string())
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.len() % 4 != 0 {
        return Err("Invalid base64 length".to_string());
    }
    let mut out = Vec::with_capacity((clean.len() / 4) * 3);
    let val = |b: u8| -> Result<u8, String> {
        match b {
            b'A'..=b'Z' => Ok(b - b'A'),
            b'a'..=b'z' => Ok(b - b'a' + 26),
            b'0'..=b'9' => Ok(b - b'0' + 52),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err("Invalid base64 character".to_string()),
        }
    };

    for chunk in clean.chunks(4) {
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        out.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = val(chunk[2])?;
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = val(chunk[3])?;
                out.push((c << 6) | d);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_valid_base64() {
        assert_eq!(decode_base64("SGVsbG8h").unwrap(), b"Hello!");
        assert_eq!(decode_base64("SGVsbG8=").unwrap(), b"Hello");
        assert_eq!(decode_base64("SGVsbA==").unwrap(), b"Hell");
        assert!(decode_base64("abc").is_err());
    }

    #[test]
    fn advisory_cache_and_locale_do_not_false_fail() {
        assert_eq!(eval_advisory_country_status(Some("cn")), CheckStatus::Info);
        assert_eq!(eval_advisory_country_status(Some("us")), CheckStatus::Pass);
        assert_eq!(eval_country_status(Some("cn")), CheckStatus::Fail);
        assert!(is_advisory_cn_or_blocked(Some("cn")));
        assert!(!is_advisory_cn_or_blocked(Some("us")));
        assert_eq!(eval_locale_status(Some("zh-CN")), CheckStatus::Pass);
        assert_eq!(eval_locale_status(Some("en-US")), CheckStatus::Pass);
        assert_eq!(eval_locale_status(None), CheckStatus::Info);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            run_diagnostics,
            check_chrome_running,
            force_close_chrome,
            apply_fix,
            restore_backup,
            open_external_url,
            launch_chrome_override,
            save_export_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running GlicDoctor");
}
