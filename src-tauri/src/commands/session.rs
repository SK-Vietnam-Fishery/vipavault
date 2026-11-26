use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use zeroize::Zeroize;

use crate::vault::{Profile, VaultError, VaultStore};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ApiError {
    pub code: &'static str,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code)
    }
}

impl From<VaultError> for ApiError {
    fn from(value: VaultError) -> Self {
        Self { code: value.code() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VaultStatusDto {
    pub unlocked: bool,
    pub profile_id: Option<String>,
    pub display_name: Option<String>,
}

pub struct VaultSession {
    store: VaultStore,
    open: Option<crate::vault::OpenVault>,
}

impl VaultSession {
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            store: VaultStore::new(data_dir),
            open: None,
        }
    }

    pub fn status(&self) -> VaultStatusDto {
        match &self.open {
            Some(open) => VaultStatusDto {
                unlocked: true,
                profile_id: Some(open.profile().id.clone()),
                display_name: Some(open.profile().display_name.clone()),
            },
            None => VaultStatusDto {
                unlocked: false,
                profile_id: None,
                display_name: None,
            },
        }
    }

    pub fn list_profiles(&self) -> Result<Vec<Profile>, ApiError> {
        self.store.list_profiles().map_err(ApiError::from)
    }

    pub fn create(&mut self, display_name: String, mut password: String) -> Result<Profile, ApiError> {
        let result = self.create_with_password(&display_name, &password);
        password.zeroize();
        result
    }

    pub fn open(&mut self, profile_id: String, mut password: String) -> Result<Profile, ApiError> {
        let result = self.open_with_password(&profile_id, &password);
        password.zeroize();
        result
    }

    pub fn dashboard(&self, include_admin: bool) -> Result<crate::vault::Dashboard, ApiError> {
        let Some(open) = &self.open else {
            return Err(ApiError { code: "locked" });
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or(0);
        crate::vault::summary(open.connection()?, now, include_admin).map_err(ApiError::from)
    }

    pub fn lock(&mut self) -> Result<(), ApiError> {
        if let Some(open) = self.open.take() {
            open.lock().map_err(ApiError::from)?;
        }
        Ok(())
    }

    fn create_with_password(&mut self, display_name: &str, password: &str) -> Result<Profile, ApiError> {
        if self.open.is_some() {
            return Err(ApiError { code: "session_open" });
        }
        let open = self.store.create(display_name, password)?;
        let profile = open.profile().clone();
        self.open = Some(open);
        Ok(profile)
    }

    fn open_with_password(&mut self, profile_id: &str, password: &str) -> Result<Profile, ApiError> {
        if self.open.is_some() {
            return Err(ApiError { code: "session_open" });
        }
        let open = self.store.open(profile_id, password)?;
        let profile = open.profile().clone();
        self.open = Some(open);
        Ok(profile)
    }
}

pub struct AppState {
    pub session: Mutex<VaultSession>,
    pub settings_path: PathBuf,
}

impl AppState {
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        let data_dir = data_dir.into();
        Self {
            session: Mutex::new(VaultSession::new(&data_dir)),
            settings_path: data_dir.join("app_settings.json"),
        }
    }
}

pub fn default_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("VIPAVAULT_DATA_DIR") {
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
    }
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".vipavault")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use uuid::Uuid;

    fn temp_session() -> (PathBuf, VaultSession) {
        let dir = std::env::temp_dir().join(format!("vipavault-cmd-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        (dir.clone(), VaultSession::new(dir))
    }

    #[test]
    fn empty_password_is_a_stable_code() {
        let (dir, mut session) = temp_session();
        let error = session.create("Vipa".into(), String::new()).unwrap_err();
        assert_eq!(error.code, "empty_password");
        assert_eq!(error.to_string(), "empty_password");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn second_open_is_rejected_until_lock_and_errors_omit_password() {
        let (dir, mut session) = temp_session();
        let password = "test-password-production".to_string();
        let profile = session.create("Vipa".into(), password).unwrap();

        let blocked = session
            .open(profile.id.clone(), "other-password".into())
            .unwrap_err();
        assert_eq!(blocked.code, "session_open");

        session.lock().unwrap();
        assert!(!session.status().unlocked);

        let wrong = "nope-not-the-password".to_string();
        let error = session.open(profile.id.clone(), wrong.clone()).unwrap_err();
        assert_eq!(error.code, "unlock_failed");
        let rendered = format!("{error:?} {error}");
        assert!(!rendered.contains("nope-not-the-password"));
        assert!(!rendered.contains("test-password-production"));

        let profiles = fs::read_to_string(dir.join("profiles.json")).unwrap();
        assert!(!profiles.contains("test-password-production"));
        let _ = fs::remove_dir_all(dir);
    }
}
