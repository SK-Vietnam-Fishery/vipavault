export type Profile = {
  id: string;
  display_name: string;
};

export type MachineRole = "admin" | "viewer";

export type AppSettings = {
  machine_role: MachineRole;
  sync_enabled: boolean;
  operator_email: string | null;
  operator_label: string;
};

export type VaultClient = {
  listProfiles: () => Promise<Profile[]>;
  createVault: (displayName: string, password: string) => Promise<Profile>;
  openVault: (profileId: string, password: string) => Promise<Profile>;
  lockVault: () => Promise<void>;
  getAppSettings: () => Promise<AppSettings>;
  setOperatorEmail: (email: string) => Promise<AppSettings>;
};
