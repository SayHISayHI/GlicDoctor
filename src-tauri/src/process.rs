use crate::chrome_paths::detect_chrome_executable;
use crate::models::ChromeProcessState;
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Default)]
pub struct PolicySummary {
    pub managed_policies_found: Vec<String>,
    pub proxy_enabled: Option<bool>,
    pub proxy_server: Option<String>,
    pub tun_detected: Option<bool>,
    pub tun_adapter_name: Option<String>,
}

pub fn check_chrome_processes() -> ChromeProcessState {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq chrome.exe", "/FO", "CSV", "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        if let Ok(out) = output {
            let text = String::from_utf8_lossy(&out.stdout);
            let count = text
                .lines()
                .filter(|line| line.to_ascii_lowercase().contains("chrome.exe"))
                .count();
            return ChromeProcessState {
                running: count > 0,
                count,
            };
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(out) = Command::new("pgrep").args(["-f", "chrome"]).output() {
            let count = String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .count();
            return ChromeProcessState {
                running: count > 0,
                count,
            };
        }
    }

    ChromeProcessState {
        running: false,
        count: 0,
    }
}

pub fn inspect_windows_environment() -> PolicySummary {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::*;
        use winreg::RegKey;

        let mut summary = PolicySummary::default();

        // Check Chrome Enterprise Policies
        for (root_name, root) in [
            ("HKLM", RegKey::predef(HKEY_LOCAL_MACHINE)),
            ("HKCU", RegKey::predef(HKEY_CURRENT_USER)),
        ] {
            if let Ok(pol) = root.open_subkey("SOFTWARE\\Policies\\Google\\Chrome") {
                for val_res in pol.enum_values() {
                    if let Ok((name, _)) = val_res {
                        let lower = name.to_ascii_lowercase();
                        if lower.contains("gemini")
                            || lower.contains("genai")
                            || lower.contains("ai")
                            || lower.contains("glic")
                            || lower.contains("variations")
                        {
                            summary
                                .managed_policies_found
                                .push(format!("{root_name}: {name}"));
                        }
                    }
                }
            }
        }

        // Check System Proxy Settings
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(inet) =
            hkcu.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings")
        {
            let enabled: Result<u32, _> = inet.get_value("ProxyEnable");
            if let Ok(val) = enabled {
                summary.proxy_enabled = Some(val != 0);
            }
            if let Ok(server) = inet.get_value::<String, _>("ProxyServer") {
                if !server.trim().is_empty() {
                    summary.proxy_server = Some(server);
                }
            }
        }

        // Heuristic TUN / VPN adapter check via UTF-8 ipconfig /all
        if let Ok(out) = Command::new("cmd")
            .args(["/C", "chcp 65001 >nul && ipconfig /all"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            let keywords = [
                "wintun", "mihomo", "clash", "sing-box", "nekobox", "v2ray", "wireguard",
                "tun", "utun", "meta", "clash-verge", "flclash",
            ];
            let mut detected_name: Option<String> = None;
            let mut current_adapter = String::new();
            for line in text.lines() {
                if !line.starts_with(' ') && !line.trim().is_empty() {
                    let raw_name = line.trim().trim_end_matches(':');
                    current_adapter = raw_name
                        .strip_prefix("Unknown adapter ")
                        .unwrap_or(raw_name)
                        .to_string();
                }
                let lower = line.to_ascii_lowercase();
                if keywords.iter().any(|kw| lower.contains(kw)) {
                    detected_name = Some(if current_adapter.is_empty() {
                        line.trim().to_string()
                    } else {
                        current_adapter.clone()
                    });
                    break;
                }
            }
            summary.tun_detected = Some(detected_name.is_some());
            summary.tun_adapter_name = detected_name;
        }

        return summary;
    }

    #[cfg(not(target_os = "windows"))]
    {
        PolicySummary::default()
    }
}

pub fn open_url_in_browser(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Only http/https URLs are supported".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Failed to open URL: {e}"))?;
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("Failed to open URL: {e}"))?;
        return Ok(());
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|e| format!("Failed to open URL: {e}"))?;
        return Ok(());
    }
}

pub fn launch_chrome_with_country_override() -> Result<(), String> {
    let exe = detect_chrome_executable()
        .ok_or_else(|| "Chrome executable not found in standard installation paths".to_string())?;

    #[cfg(target_os = "windows")]
    {
        Command::new(exe)
            .arg("--variations-override-country=us")
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Failed to launch Chrome: {e}"))?;
        return Ok(());
    }

    #[cfg(not(target_os = "windows"))]
    {
        Command::new(exe)
            .arg("--variations-override-country=us")
            .spawn()
            .map_err(|e| format!("Failed to launch Chrome: {e}"))?;
        Ok(())
    }
}

pub fn force_close_chrome_processes() -> Result<ChromeProcessState, String> {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("taskkill")
            .args(["/IM", "chrome.exe", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Failed to execute taskkill: {e}"))?;
        std::thread::sleep(std::time::Duration::from_millis(350));
        return Ok(check_chrome_processes());
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = Command::new("pkill").args(["-f", "chrome"]).output();
        std::thread::sleep(std::time::Duration::from_millis(300));
        Ok(check_chrome_processes())
    }
}
