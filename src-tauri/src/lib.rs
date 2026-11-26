pub mod commands;
pub mod confuse;
pub mod providers;
pub mod sync;
pub mod vault;

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppStatus {
    pub app_name: &'static str,
    pub version: &'static str,
}

pub fn app_info() -> AppStatus {
    AppStatus {
        app_name: "VipaVault",
        version: env!("CARGO_PKG_VERSION"),
    }
}

/// Tauri builder for the desktop shell — safe to compile under `cargo test` (no `dist/`).
pub fn build_app() -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default()
        .manage(commands::AppState::new(commands::default_data_dir()))
        .invoke_handler(tauri::generate_handler![
            commands::app_status,
            commands::vault_status,
            commands::list_profiles,
            commands::create_vault,
            commands::open_vault,
            commands::lock_vault,
            commands::get_app_settings,
            commands::set_operator_email,
            commands::dashboard_summary
        ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_exposes_package_version() {
        let status = app_info();

        assert_eq!(status.app_name, "VipaVault");
        assert_eq!(status.version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn build_app_registers_app_status_command() {
        let _app = build_app();
    }
}
