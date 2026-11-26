import { invoke } from "@tauri-apps/api/core";

import type { AppSettings, Dashboard, Profile, VaultClient } from "./types";

export const tauriClient: VaultClient = {
  listProfiles: () => invoke<Profile[]>("list_profiles"),
  createVault: (displayName, password) =>
    invoke<Profile>("create_vault", { displayName, password }),
  openVault: (profileId, password) =>
    invoke<Profile>("open_vault", { profileId, password }),
  lockVault: () => invoke<void>("lock_vault"),
  getAppSettings: () => invoke<AppSettings>("get_app_settings"),
  setOperatorEmail: (email) => invoke<AppSettings>("set_operator_email", { email }),
  dashboardSummary: () => invoke<Dashboard>("dashboard_summary"),
};
