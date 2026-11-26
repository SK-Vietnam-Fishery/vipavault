mod session;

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
    mut password: String,
) -> Result<Profile, ApiError> {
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
pub fn lock_vault(state: State<'_, AppState>) -> Result<(), ApiError> {
    let mut session = state.session.lock().map_err(|_| ApiError {
        code: "lock_poisoned",
    })?;
    session.lock()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_status_returns_app_info() {
        assert_eq!(app_status(), app_info());
    }
}
