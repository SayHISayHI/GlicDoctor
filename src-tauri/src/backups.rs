use crate::models::BackupEntry;
use chrono::Local;
use std::path::{Path, PathBuf};

const BACKUP_PREFIX: &str = "_glic_doctor_backup_";

fn collect_target_files(user_data_dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for fixed in ["Local State", "VariationsSeedV2", "VariationsSafeSeedV2"] {
        let rel = PathBuf::from(fixed);
        if user_data_dir.join(&rel).exists() {
            files.push(rel);
        }
    }

    if let Ok(entries) = std::fs::read_dir(user_data_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name == "Default" || name.starts_with("Profile ") {
                let rel = PathBuf::from(&name).join("Preferences");
                if user_data_dir.join(&rel).exists() {
                    files.push(rel);
                }
            }
        }
    }
    files
}

pub fn list_backups(user_data_dir: &Path) -> Vec<BackupEntry> {
    let mut backups = Vec::new();
    let Ok(entries) = std::fs::read_dir(user_data_dir) else {
        return backups;
    };

    for entry in entries.flatten() {
        let fname = entry.file_name().to_string_lossy().to_string();
        if !entry.path().is_dir() {
            continue;
        }
        if !(fname.starts_with(BACKUP_PREFIX) || fname.starts_with("_gemini_fix_backup_")) {
            continue;
        }

        let mut files = Vec::new();
        let mut total_bytes = 0u64;
        for rel in collect_target_files(user_data_dir) {
            let candidate = entry.path().join(&rel);
            if let Ok(meta) = std::fs::metadata(&candidate) {
                files.push(rel.to_string_lossy().replace('\\', "/"));
                total_bytes += meta.len();
            }
        }

        let label = fname
            .strip_prefix(BACKUP_PREFIX)
            .or_else(|| fname.strip_prefix("_gemini_fix_backup_"))
            .unwrap_or(&fname)
            .to_string();

        backups.push(BackupEntry {
            id: fname,
            timestamp_label: label,
            path: entry.path().to_string_lossy().to_string(),
            files,
            total_bytes,
        });
    }

    backups.sort_by(|a, b| b.id.cmp(&a.id));
    backups
}

pub fn create_backup(user_data_dir: &Path) -> Result<(String, Vec<PathBuf>), String> {
    let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let backup_id = format!("{BACKUP_PREFIX}{stamp}");
    let backup_dir = user_data_dir.join(&backup_id);
    std::fs::create_dir_all(&backup_dir)
        .map_err(|e| format!("Failed to create backup directory: {e}"))?;

    let targets = collect_target_files(user_data_dir);
    for rel in &targets {
        let src = user_data_dir.join(rel);
        let dst = backup_dir.join(rel);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create backup subdirectory: {e}"))?;
        }
        std::fs::copy(&src, &dst)
            .map_err(|e| format!("Failed to back up {}: {e}", rel.display()))?;
    }

    Ok((backup_id, targets))
}

pub fn restore_from_backup(user_data_dir: &Path, backup_id: &str) -> Result<Vec<String>, String> {
    if !(backup_id.starts_with(BACKUP_PREFIX) || backup_id.starts_with("_gemini_fix_backup_"))
        || backup_id.contains("..")
        || backup_id.contains('/')
        || backup_id.contains('\\')
    {
        return Err("Invalid backup identifier".to_string());
    }

    let backup_dir = user_data_dir.join(backup_id);
    if !backup_dir.is_dir() {
        return Err(format!("Backup directory not found: {backup_id}"));
    }

    let mut restored = Vec::new();
    let mut stack = vec![PathBuf::new()];
    while let Some(rel_dir) = stack.pop() {
        let cur = backup_dir.join(&rel_dir);
        let entries = std::fs::read_dir(&cur)
            .map_err(|e| format!("Failed to read backup directory: {e}"))?;
        for entry in entries.flatten() {
            let rel = if rel_dir.as_os_str().is_empty() {
                PathBuf::from(entry.file_name())
            } else {
                rel_dir.join(entry.file_name())
            };
            if entry.path().is_dir() {
                stack.push(rel);
            } else {
                let dst = user_data_dir.join(&rel);
                if let Some(parent) = dst.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("Failed to prepare restore directory: {e}"))?;
                }
                std::fs::copy(entry.path(), &dst)
                    .map_err(|e| format!("Failed to restore {}: {e}", rel.display()))?;
                restored.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }

    Ok(restored)
}
