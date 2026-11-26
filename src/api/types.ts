export type Profile = {
  id: string;
  display_name: string;
};

export type VaultClient = {
  listProfiles: () => Promise<Profile[]>;
  createVault: (displayName: string, password: string) => Promise<Profile>;
  openVault: (profileId: string, password: string) => Promise<Profile>;
  lockVault: () => Promise<void>;
};
