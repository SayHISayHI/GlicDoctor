use serde_json::Value;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct PrefsSummary {
    pub previously_not_allowed: Option<bool>,
    pub last_ready_state: Option<i64>,
    pub languages: String,
    pub country_id: Option<i64>,
    pub country_label: Option<String>,
    pub country_at_install_label: Option<String>,
    pub has_account: bool,
}

pub fn decode_country_id(id: i64) -> Option<String> {
    if id <= 0 || id > 0xFFFF {
        return None;
    }
    let c1 = ((id >> 8) & 0xFF) as u8;
    let c2 = (id & 0xFF) as u8;
    if c1.is_ascii_uppercase() && c2.is_ascii_uppercase() {
        Some(format!("{}{}", c1 as char, c2 as char))
    } else {
        None
    }
}

pub fn inspect_preferences(val: &Value) -> PrefsSummary {
    let glic = val.get("glic");
    let previously_not_allowed = glic
        .and_then(|v| v.get("previously_not_allowed"))
        .and_then(|v| v.as_bool());
    let last_ready_state = glic
        .and_then(|v| v.get("profile_enablement"))
        .and_then(|v| v.get("last_ready_state"))
        .and_then(|v| v.as_i64());

    let accept_langs = val
        .get("intl")
        .and_then(|v| v.get("accept_languages"))
        .and_then(|v| v.as_str());
    let selected_langs = val
        .get("intl")
        .and_then(|v| v.get("selected_languages"))
        .and_then(|v| v.as_str());
    let languages = accept_langs
        .or(selected_langs)
        .unwrap_or("unknown")
        .to_string();

    let country_id = val.get("countryid").and_then(|v| v.as_i64());
    let country_label = country_id.and_then(decode_country_id);
    let country_at_install_label = val
        .get("countryid_at_install")
        .and_then(|v| v.as_i64())
        .and_then(decode_country_id);

    let has_account = val
        .get("gaia_cookie")
        .and_then(|v| v.get("last_list_accounts_binary_data"))
        .and_then(|v| v.as_str())
        .map(|s| !s.is_empty())
        .unwrap_or(false)
        || val
            .get("account_info")
            .and_then(|v| v.as_array())
            .map(|a| !a.is_empty())
            .unwrap_or(false);

    PrefsSummary {
        previously_not_allowed,
        last_ready_state,
        languages,
        country_id,
        country_label,
        country_at_install_label,
        has_account,
    }
}

pub fn patch_preferences_file(path: &Path) -> Result<bool, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    let mut val: Value = serde_json::from_str(&raw).map_err(|e| format!("Invalid Preferences JSON: {e}"))?;

    let mut changed = false;
    if let Some(glic_obj) = val.get_mut("glic").and_then(|v| v.as_object_mut()) {
        if glic_obj.get("previously_not_allowed").and_then(|v| v.as_bool()) == Some(true) {
            glic_obj.insert("previously_not_allowed".to_string(), Value::Bool(false));
            changed = true;
        }
    }

    if !changed {
        return Ok(false);
    }

    let out = serde_json::to_string(&val).map_err(|e| format!("Failed to serialize Preferences: {e}"))?;
    std::fs::write(path, out).map_err(|e| format!("Failed to write {}: {e}", path.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_country_ids() {
        assert_eq!(decode_country_id(17230).as_deref(), Some("CN"));
        assert_eq!(decode_country_id(21843).as_deref(), Some("US"));
        assert_eq!(decode_country_id(0), None);
    }
}
