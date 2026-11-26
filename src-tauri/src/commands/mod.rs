mod session;
mod settings;

use tauri::State;
use zeroize::Zeroize;

use crate::vault::Profile;
use crate::{app_info, AppStatus};

pub use session::{default_data_dir, ApiError, AppState, VaultStatusDto};

#[tauri::command]
pub fn app_status() -> AppStatus {
    app_info()
}

#[tauri::command]
pub fn vault_status(state: State<'_, AppState>) -> Result<VaultStatusDto, ApiError> {
    let session = state.session.lock().map_err(|_| ApiError {
        code: "lock_poisoned",
    })?;
    Ok(session.status())
}

#[tauri::command]
pub fn list_profiles(state: State<'_, AppState>) -> Result<Vec<Profile>, ApiError> {
    let session = state.session.lock().map_err(|_| ApiError {
        code: "lock_poisoned",
    })?;
    session.list_profiles()
}

#[tauri::command]
pub fn create_vault(
    state: State<'_, AppState>,
    display_name: String,
    password: String,
) -> Result<Profile, ApiError> {
    create_vault_in(&state, display_name, password)
}

pub(crate) fn create_vault_in(
    state: &AppState,
    display_name: String,
    mut password: String,
) -> Result<Profile, ApiError> {
    let settings = settings::load(&state.settings_path);
    if let Err(error) = settings::ensure_write(settings.machine_role) {
        password.zeroize();
        return Err(error);
    }
    match state.session.lock() {
        Ok(mut session) => session.create(display_name, password),
        Err(_) => {
            password.zeroize();
            Err(ApiError {
                code: "lock_poisoned",
            })
        }
    }
}

#[tauri::command]
pub fn open_vault(
    state: State<'_, AppState>,
    profile_id: String,
    mut password: String,
) -> Result<Profile, ApiError> {
    match state.session.lock() {
        Ok(mut session) => session.open(profile_id, password),
        Err(_) => {
            password.zeroize();
            Err(ApiError {
                code: "lock_poisoned",
            })
        }
    }
}

#[tauri::command]
pub fn dashboard_summary(state: State<'_, AppState>) -> Result<crate::vault::Dashboard, ApiError> {
    let settings = settings::load(&state.settings_path);
    let include_admin = settings.machine_role == settings::MachineRole::Admin;
    let session = state.session.lock().map_err(|_| ApiError {
        code: "lock_poisoned",
    })?;
    session.dashboard(include_admin)
}

#[tauri::command]
pub fn lock_vault(state: State<'_, AppState>) -> Result<(), ApiError> {
    let mut session = state.session.lock().map_err(|_| ApiError {
        code: "lock_poisoned",
    })?;
    session.lock()
}

#[tauri::command]
pub fn get_app_settings(state: State<'_, AppState>) -> settings::AppSettings {
    settings::load(&state.settings_path)
}

#[tauri::command]
pub fn set_operator_email(
    state: State<'_, AppState>,
    email: String,
) -> Result<settings::AppSettings, ApiError> {
    settings::set_operator_email(&state.settings_path, &email)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_status_returns_app_info() {
        assert_eq!(app_status(), app_info());
    }

    #[test]
    fn viewer_cannot_create_a_vault() {
        let dir = std::env::temp_dir().join(format!("vipavault-role-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("app_settings.json"),
            r#"{"machine_role":"viewer","sync_enabled":false}"#,
        )
        .unwrap();
        let state = AppState::new(&dir);
        let error = create_vault_in(&state, "Vipa".into(), "secret".into()).unwrap_err();
        assert_eq!(error.code, "viewer_readonly");
        assert!(!format!("{error:?}").contains("secret"));
    }

    #[test]
    fn dashboard_requires_an_open_vault() {
        let dir = std::env::temp_dir().join(format!("vipavault-dash-lock-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let state = AppState::new(&dir);
        let session = state.session.lock().unwrap();
        assert_eq!(session.dashboard(false).unwrap_err().code, "locked");
    }
}
