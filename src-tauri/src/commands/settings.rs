use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::session::ApiError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MachineRole {
    Admin,
    Viewer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppSettings {
    pub machine_role: MachineRole,
    pub sync_enabled: bool,
    pub operator_email: Option<String>,
    pub operator_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Stored {
    machine_role: String,
    sync_enabled: bool,
    #[serde(default)]
    operator_email: Option<String>,
}

pub fn load(path: &Path) -> AppSettings {
    let fallback = os_user();
    let Some(stored) = read_stored(path) else {
        if path.exists() {
            return closed(fallback, None);
        }
        return AppSettings {
            machine_role: MachineRole::Admin,
            sync_enabled: true,
            operator_email: None,
            operator_label: fallback,
        };
    };
    let email = blank_to_none(stored.operator_email);
    let label = email.clone().unwrap_or_else(|| fallback.clone());
    match stored.machine_role.as_str() {
        "admin" => AppSettings {
            machine_role: MachineRole::Admin,
            sync_enabled: stored.sync_enabled,
            operator_email: email,
            operator_label: label,
        },
        "viewer" => AppSettings {
            machine_role: MachineRole::Viewer,
            sync_enabled: stored.sync_enabled,
            operator_email: email,
            operator_label: label,
        },
        _ => closed(label, email),
    }
}

pub fn set_operator_email(path: &Path, email: &str) -> Result<AppSettings, ApiError> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Ok(load(path));
    }
    if !email_format(trimmed) {
        return Err(ApiError {
            code: "invalid_email",
        });
    }
    let mut stored = read_stored(path).unwrap_or(Stored {
        machine_role: "admin".into(),
        sync_enabled: true,
        operator_email: None,
    });
    stored.operator_email = Some(trimmed.to_string());
    write_stored(path, &stored)?;
    Ok(load(path))
}

pub fn ensure_write(role: MachineRole) -> Result<(), ApiError> {
    match role {
        MachineRole::Admin => Ok(()),
        MachineRole::Viewer => Err(ApiError {
            code: "viewer_readonly",
        }),
    }
}

pub fn ensure_provider_api(_role: MachineRole, sync_enabled: bool) -> Result<(), ApiError> {
    if sync_enabled {
        Ok(())
    } else {
        Err(ApiError {
            code: "sync_disabled",
        })
    }
}

pub fn email_format(value: &str) -> bool {
    if value.contains(' ') || value.chars().filter(|ch| *ch == '@').count() != 1 {
        return false;
    }
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

fn read_stored(path: &Path) -> Option<Stored> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_stored(path: &Path, stored: &Stored) -> Result<(), ApiError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| ApiError { code: "io" })?;
    }
    let text = serde_json::to_string_pretty(stored).map_err(|_| ApiError { code: "io" })?;
    fs::write(path, text).map_err(|_| ApiError { code: "io" })
}

fn closed(label: String, email: Option<String>) -> AppSettings {
    AppSettings {
        machine_role: MachineRole::Viewer,
        sync_enabled: false,
        operator_email: email,
        operator_label: label,
    }
}

fn blank_to_none(value: Option<String>) -> Option<String> {
    value.and_then(|email| {
        let trimmed = email.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

fn os_user() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "operator".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn dir() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("vipavault-settings-{}", Uuid::new_v4()));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn missing_file_is_admin_and_labels_with_os_user() {
        let path = dir().join("app_settings.json");
        let settings = load(&path);
        assert_eq!(settings.machine_role, MachineRole::Admin);
        assert!(settings.sync_enabled);
        assert!(settings.operator_email.is_none());
        assert!(!settings.operator_label.is_empty());
        assert!(!path.exists());
    }

    #[test]
    fn regex_rejects_bad_email_and_empty_does_not_write() {
        let root = dir();
        let path = root.join("app_settings.json");
        let error = set_operator_email(&path, "not-an-email").unwrap_err();
        assert_eq!(error.code, "invalid_email");
        assert!(!path.exists());

        let unchanged = set_operator_email(&path, "  ").unwrap();
        assert!(unchanged.operator_email.is_none());
        assert!(!path.exists());

        let saved = set_operator_email(&path, "it@vipa.vn").unwrap();
        assert_eq!(saved.operator_email.as_deref(), Some("it@vipa.vn"));
        assert_eq!(saved.operator_label, "it@vipa.vn");
        assert!(email_format("it@vipa.vn"));
        assert!(!email_format("a@localhost"));
    }

    #[test]
    fn guards_block_viewer_writes_and_disabled_sync() {
        assert_eq!(
            ensure_write(MachineRole::Viewer).unwrap_err().code,
            "viewer_readonly"
        );
        ensure_write(MachineRole::Admin).unwrap();
        assert_eq!(
            ensure_provider_api(MachineRole::Admin, false)
                .unwrap_err()
                .code,
            "sync_disabled"
        );
        ensure_provider_api(MachineRole::Admin, true).unwrap();
    }

    #[test]
    fn invalid_role_fails_closed() {
        let path = dir().join("app_settings.json");
        fs::write(
            &path,
            r#"{"machine_role":"owner","sync_enabled":true,"operator_email":"a@b.co"}"#,
        )
        .unwrap();
        let settings = load(&path);
        assert_eq!(settings.machine_role, MachineRole::Viewer);
        assert!(!settings.sync_enabled);
    }
}
