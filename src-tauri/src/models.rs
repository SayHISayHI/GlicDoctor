use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailRow {
    pub key: String,
    pub value: String,
    pub expected: Option<String>,
    pub status: CheckStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticCheck {
    pub id: String,
    pub layer: String,
    pub title_zh: String,
    pub title_en: String,
    pub status: CheckStatus,
    pub summary_zh: String,
    pub summary_en: String,
    pub detail_rows: Vec<DetailRow>,
    pub fixable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileReport {
    pub dir_name: String,
    pub display_name: String,
    pub is_glic_eligible: Option<bool>,
    pub previously_not_allowed: Option<bool>,
    pub last_ready_state: Option<i64>,
    pub hosted_domain: Option<String>,
    pub languages: String,
    pub country_id: Option<i64>,
    pub country_label: Option<String>,
    pub country_at_install_label: Option<String>,
    pub has_account: bool,
    pub status: CheckStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EndpointProbe {
    pub name: String,
    pub url: String,
    pub reachable: bool,
    pub status_code: Option<u16>,
    pub latency_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkProbe {
    pub exit_country: Option<String>,
    pub exit_ip_masked: Option<String>,
    pub variations_x_country: Option<String>,
    pub proxy_enabled: Option<bool>,
    pub proxy_server: Option<String>,
    pub tun_detected: Option<bool>,
    pub tun_adapter_name: Option<String>,
    pub endpoints: Vec<EndpointProbe>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEntry {
    pub id: String,
    pub timestamp_label: String,
    pub path: String,
    pub files: Vec<String>,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsReport {
    pub generated_at: String,
    pub os_label: String,
    pub chrome_running: bool,
    pub chrome_process_count: usize,
    pub chrome_version: Option<String>,
    pub user_data_dir: Option<String>,
    pub app_locale: Option<String>,
    pub overall_status: CheckStatus,
    pub fixable_issues_count: usize,
    pub has_cn_cache: bool,
    pub blocking_reason_zh: String,
    pub blocking_reason_en: String,
    pub checks: Vec<DiagnosticCheck>,
    pub profiles: Vec<ProfileReport>,
    pub network: NetworkProbe,
    pub backups: Vec<BackupEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixResult {
    pub success: bool,
    pub message_zh: String,
    pub message_en: String,
    pub backup_id: Option<String>,
    pub modified_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeProcessState {
    pub running: bool,
    pub count: usize,
}
