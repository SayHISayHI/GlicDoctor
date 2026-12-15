use serde_json::{json, Map, Value};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct LocalStateSummary {
    pub app_locale: Option<String>,
    pub chrome_version: Option<String>,
    pub variations_country: Option<String>,
    pub permanent_consistency_country: Option<String>,
    pub safe_seed_permanent_country: Option<String>,
    pub safe_seed_session_country: Option<String>,
    pub launcher_enabled: Option<bool>,
    pub profile_cache: Vec<(String, String, Option<bool>, Option<String>)>,
}

pub fn inspect_local_state(val: &Value) -> LocalStateSummary {
    let app_locale = val
        .get("intl")
        .and_then(|v| v.get("app_locale"))
        .and_then(|v| v.as_str())
        .map(ToString::to_string);

    let variations_country = val
        .get("variations_country")
        .and_then(|v| v.as_str())
        .map(ToString::to_string);

    let vpcc = val.get("variations_permanent_consistency_country").and_then(|v| v.as_array());
    let chrome_version = vpcc
        .and_then(|arr| arr.first())
        .and_then(|v| v.as_str())
        .map(ToString::to_string);
    let permanent_consistency_country = vpcc
        .and_then(|arr| arr.get(1))
        .and_then(|v| v.as_str())
        .map(ToString::to_string);

    let safe_seed_permanent_country = val
        .get("variations_safe_seed_permanent_consistency_country")
        .and_then(|v| v.as_str())
        .map(ToString::to_string);

    let safe_seed_session_country = val
        .get("variations_safe_seed_session_consistency_country")
        .and_then(|v| v.as_str())
        .map(ToString::to_string);

    let launcher_enabled = val
        .get("glic")
        .and_then(|v| v.get("launcher_enabled"))
        .and_then(|v| v.as_bool());

    let mut profile_cache = Vec::new();
    if let Some(cache) = val
        .get("profile")
        .and_then(|v| v.get("info_cache"))
        .and_then(|v| v.as_object())
    {
        for (dir_name, info) in cache {
            let display_name = info
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(dir_name)
                .to_string();
            let eligible = info.get("is_glic_eligible").and_then(|v| v.as_bool());
            let hosted_domain = info
                .get("hosted_domain")
                .and_then(|v| v.as_str())
                .map(ToString::to_string);
            profile_cache.push((dir_name.clone(), display_name, eligible, hosted_domain));
        }
        profile_cache.sort_by(|a, b| a.0.cmp(&b.0));
    }

    LocalStateSummary {
        app_locale,
        chrome_version,
        variations_country,
        permanent_consistency_country,
        safe_seed_permanent_country,
        safe_seed_session_country,
        launcher_enabled,
        profile_cache,
    }
}

pub fn patch_local_state_value(
    val: &mut Value,
    target_country: &str,
    set_en_us_locale: bool,
) -> bool {
    let mut changed = false;
    let Some(obj) = val.as_object_mut() else {
        return false;
    };

    if set_en_us_locale {
        let intl_entry = obj
            .entry("intl".to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(intl_obj) = intl_entry.as_object_mut() {
            if intl_obj.get("app_locale").and_then(|v| v.as_str()) != Some("en-US") {
                intl_obj.insert("app_locale".to_string(), Value::String("en-US".to_string()));
                changed = true;
            }
        }
    }

    for key in [
        "variations_country",
        "variations_safe_seed_permanent_consistency_country",
        "variations_safe_seed_session_consistency_country",
    ] {
        if obj.get(key).and_then(|v| v.as_str()) != Some(target_country) {
            obj.insert(key.to_string(), Value::String(target_country.to_string()));
            changed = true;
        }
    }

    match obj.get("variations_permanent_consistency_country").and_then(|v| v.as_array()) {
        Some(arr) if !arr.is_empty() => {
            let ver = arr[0].as_str().unwrap_or("157.0.0.0").to_string();
            let cur_country = arr.get(1).and_then(|v| v.as_str());
            if cur_country != Some(target_country) {
                obj.insert(
                    "variations_permanent_consistency_country".to_string(),
                    json!([ver, target_country]),
                );
                changed = true;
            }
        }
        _ => {
            obj.insert(
                "variations_permanent_consistency_country".to_string(),
                json!(["157.0.0.0", target_country]),
            );
            changed = true;
        }
    }

    let glic_entry = obj
        .entry("glic".to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if let Some(glic_obj) = glic_entry.as_object_mut() {
        if glic_obj.get("launcher_enabled").and_then(|v| v.as_bool()) != Some(true) {
            glic_obj.insert("launcher_enabled".to_string(), Value::Bool(true));
            changed = true;
        }
    }

    if let Some(cache) = obj
        .get_mut("profile")
        .and_then(|v| v.get_mut("info_cache"))
        .and_then(|v| v.as_object_mut())
    {
        for (_dir, info) in cache.iter_mut() {
            if let Some(info_obj) = info.as_object_mut() {
                if info_obj.get("is_glic_eligible").and_then(|v| v.as_bool()) != Some(true) {
                    info_obj.insert("is_glic_eligible".to_string(), Value::Bool(true));
                    changed = true;
                }
            }
        }
    }

    changed
}

pub fn patch_local_state_file(
    path: &Path,
    target_country: &str,
    set_en_us_locale: bool,
) -> Result<bool, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    let mut val: Value = serde_json::from_str(&raw).map_err(|e| format!("Invalid Local State JSON: {e}"))?;
    let changed = patch_local_state_value(&mut val, target_country, set_en_us_locale);
    if !changed {
        return Ok(false);
    }
    let out = serde_json::to_string(&val).map_err(|e| format!("Failed to serialize Local State: {e}"))?;
    std::fs::write(path, out).map_err(|e| format!("Failed to write {}: {e}", path.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_country_and_eligibility() {
        let mut val = json!({
            "intl": { "app_locale": "zh-CN" },
            "variations_country": "cn",
            "variations_permanent_consistency_country": ["157.0.8103.79", "cn"],
            "variations_safe_seed_permanent_consistency_country": "cn",
            "variations_safe_seed_session_consistency_country": "cn",
            "profile": {
                "info_cache": {
                    "Default": { "name": "User", "is_glic_eligible": false }
                }
            }
        });

        assert!(patch_local_state_value(&mut val, "us", true));
        let summary = inspect_local_state(&val);
        assert_eq!(summary.app_locale.as_deref(), Some("en-US"));
        assert_eq!(summary.variations_country.as_deref(), Some("us"));
        assert_eq!(summary.permanent_consistency_country.as_deref(), Some("us"));
        assert_eq!(summary.chrome_version.as_deref(), Some("157.0.8103.79"));
        assert_eq!(summary.launcher_enabled, Some(true));
        assert_eq!(summary.profile_cache[0].2, Some(true));
    }
}
