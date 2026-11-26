fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&[
                "app_status",
                "vault_status",
                "list_profiles",
                "create_vault",
                "open_vault",
                "lock_vault",
                "get_app_settings",
                "set_operator_email",
                "dashboard_summary",
            ]),
        ),
    )
    .expect("failed to run tauri build");
}
