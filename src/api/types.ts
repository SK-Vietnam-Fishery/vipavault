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

export type AlertLevel = "red" | "yellow" | "green" | "none";

export type AttentionRow = {
  label: string;
  kind: string;
  alert: AlertLevel;
  expires_at: number;
  days_remaining: number;
};

export type ProviderRow = {
  provider: string;
  service_count: number;
  monthly_cost: number;
};

export type DiskRow = {
  label: string;
  used_mb: number;
  quota_mb: number;
};

export type Dashboard = {
  monthly_cost: number;
  active_services: number;
  alert_red: number;
  alert_yellow: number;
  providers: ProviderRow[];
  attention: AttentionRow[];
  email_count: number | null;
  disks: DiskRow[] | null;
};

export type VaultClient = {
  listProfiles: () => Promise<Profile[]>;
  createVault: (displayName: string, password: string) => Promise<Profile>;
  openVault: (profileId: string, password: string) => Promise<Profile>;
  lockVault: () => Promise<void>;
  getAppSettings: () => Promise<AppSettings>;
  setOperatorEmail: (email: string) => Promise<AppSettings>;
  dashboardSummary: () => Promise<Dashboard>;
};
