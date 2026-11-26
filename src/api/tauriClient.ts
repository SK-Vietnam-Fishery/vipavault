import { invoke } from "@tauri-apps/api/core";

import type { Profile, VaultClient } from "./types";

export const tauriClient: VaultClient = {
  listProfiles: () => invoke<Profile[]>("list_profiles"),
  createVault: (displayName, password) =>
    invoke<Profile>("create_vault", { displayName, password }),
  openVault: (profileId, password) =>
    invoke<Profile>("open_vault", { profileId, password }),
  lockVault: () => invoke<void>("lock_vault"),
};
