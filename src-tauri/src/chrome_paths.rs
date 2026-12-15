use std::path::PathBuf;

pub const SUPPORTED_COUNTRIES: &[&str] = &[
    "us", "ca", "gb", "au", "nz", "jp", "kr", "sg", "in", "id", "ph", "vn", "tw", "br", "mx",
];

pub const BLOCKED_COUNTRIES: &[&str] = &["cn", "hk", "mo", "ru", "by", "kp", "ir", "sy", "cu"];

pub fn is_country_supported(code: &str) -> bool {
    let lower = code.trim().to_ascii_lowercase();
    SUPPORTED_COUNTRIES.contains(&lower.as_str())
}

pub fn is_country_blocked(code: &str) -> bool {
    let lower = code.trim().to_ascii_lowercase();
    BLOCKED_COUNTRIES.contains(&lower.as_str())
}

pub fn detect_chrome_user_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            let p = PathBuf::from(local_app_data)
                .join("Google")
                .join("Chrome")
                .join("User Data");
            if p.exists() {
                return Some(p);
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            let p = PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Google")
                .join("Chrome");
            if p.exists() {
                return Some(p);
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            let p = PathBuf::from(home).join(".config").join("google-chrome");
            if p.exists() {
                return Some(p);
            }
        }
        // Fallback for WSL environments inspecting Windows Chrome
        if let Ok(entries) = std::fs::read_dir("/mnt/c/Users") {
            for entry in entries.flatten() {
                let p = entry
                    .path()
                    .join("AppData/Local/Google/Chrome/User Data");
                if p.join("Local State").exists() {
                    return Some(p);
                }
            }
        }
    }

    None
}

pub fn detect_chrome_executable() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let candidates = [
            std::env::var_os("PROGRAMFILES").map(|p| PathBuf::from(p).join("Google/Chrome/Application/chrome.exe")),
            std::env::var_os("PROGRAMFILES(X86)").map(|p| PathBuf::from(p).join("Google/Chrome/Application/chrome.exe")),
            std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Google/Chrome/Application/chrome.exe")),
        ];
        for cand in candidates.into_iter().flatten() {
            if cand.exists() {
                return Some(cand);
            }
        }
    }
    None
}
