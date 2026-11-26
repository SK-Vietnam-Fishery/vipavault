import { FormEvent, useEffect, useState } from "react";

import type { AppSettings, Dashboard, Profile, VaultClient } from "./api/types";
import { DashboardView } from "./Dashboard";

type Phase = "loading" | "form" | "open";

export function App({ client }: { client: VaultClient }) {
  const [phase, setPhase] = useState<Phase>("loading");
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [selectedId, setSelectedId] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState("");
  const [openName, setOpenName] = useState("");
  const [dashboard, setDashboard] = useState<Dashboard | null>(null);
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [emailDraft, setEmailDraft] = useState("");
  const [editingEmail, setEditingEmail] = useState(false);

  useEffect(() => {
    let cancelled = false;
    Promise.all([client.listProfiles(), client.getAppSettings()])
      .then(([rows, loaded]) => {
        if (cancelled) {
          return;
        }
        setProfiles(rows);
        setSelectedId(rows[0]?.id ?? "");
        setSettings(loaded);
        setPhase("form");
      })
      .catch(() => {
        if (!cancelled) {
          setError("Không đọc được danh sách vault.");
          setPhase("form");
        }
      });
    return () => {
      cancelled = true;
    };
  }, [client]);

  const needsEmail = settings?.operator_email == null || editingEmail;

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    if (profiles.length === 0 && displayName.trim().length === 0) {
      setError("Nhập tên vault.");
      return;
    }
    if (password.length === 0) {
      setError("Nhập mật khẩu chính.");
      return;
    }
    setError("");
    try {
      if (needsEmail && emailDraft.trim().length > 0) {
        const saved = await client.setOperatorEmail(emailDraft.trim());
        setSettings(saved);
        setEditingEmail(false);
      }
      const profile =
        profiles.length === 0
          ? await client.createVault(displayName.trim(), password)
          : await client.openVault(selectedId, password);
      setPassword("");
      setOpenName(profile.display_name);
      setDashboard(await client.dashboardSummary());
      setPhase("open");
    } catch (caught) {
      setError(messageFor(caught));
    }
  }

  async function onLock() {
    await client.lockVault();
    setOpenName("");
    setDashboard(null);
    setPhase("form");
  }

  return (
    <main className={phase === "open" ? "app-shell app-shell-open" : "app-shell"}>
      <section className="card" aria-labelledby="app-title">
        <h1 id="app-title">VipaVault</h1>
        {phase === "loading" ? <p className="muted">Đang đọc vault…</p> : null}
        {phase === "open" ? (
          <div>
            <p className="shell-meta">
              <strong data-testid="open-vault-name">{openName}</strong>
              <span data-testid="operator-label">{settings?.operator_label}</span>
              <span data-testid="role-badge">{roleText(settings)}</span>
            </p>
            <button type="button" className="secondary" onClick={onLock}>
              Khoá
            </button>
          </div>
        ) : null}
        {phase === "form" ? (
          <form onSubmit={onSubmit}>
            {profiles.length === 0 ? (
              <label>
                Tên vault
                <input
                  value={displayName}
                  onChange={(event) => setDisplayName(event.target.value)}
                />
              </label>
            ) : null}
            {profiles.length === 1 ? (
              <p>
                Vault <span data-testid="vault-name">{profiles[0].display_name}</span>
              </p>
            ) : null}
            {profiles.length >= 2 ? (
              <label>
                Vault
                <select
                  data-testid="vault-select"
                  value={selectedId}
                  onChange={(event) => setSelectedId(event.target.value)}
                >
                  {profiles.map((profile) => (
                    <option key={profile.id} value={profile.id}>
                      {profile.display_name}
                    </option>
                  ))}
                </select>
              </label>
            ) : null}
            {needsEmail ? (
              <label>
                Bạn là ai?
                <input
                  data-testid="operator-email"
                  value={emailDraft}
                  onChange={(event) => setEmailDraft(event.target.value)}
                />
              </label>
            ) : (
              <p>
                Người mở <span data-testid="operator-label">{settings?.operator_label}</span>{" "}
                <button type="button" className="secondary" onClick={() => setEditingEmail(true)}>
                  Đổi
                </button>
              </p>
            )}
            <label>
              Mật khẩu chính
              <input
                type="password"
                autoComplete="off"
                value={password}
                onChange={(event) => setPassword(event.target.value)}
              />
            </label>
            {error ? (
              <p className="error" role="alert">
                {error}
              </p>
            ) : null}
            <button type="submit" className="primary">
              {profiles.length === 0 ? "Tạo vault" : "Mở vault"}
            </button>
          </form>
        ) : null}
      </section>
      {phase === "open" && dashboard ? <DashboardView data={dashboard} /> : null}
    </main>
  );
}

function messageFor(caught: unknown): string {
  const code =
    typeof caught === "object" && caught !== null && "code" in caught
      ? String((caught as { code: unknown }).code)
      : "";
  if (code === "unlock_failed") {
    return "Mật khẩu không đúng.";
  }
  if (code === "empty_display_name") {
    return "Nhập tên vault.";
  }
  if (code === "empty_password") {
    return "Nhập mật khẩu chính.";
  }
  if (code === "invalid_email") {
    return "Email không đúng định dạng.";
  }
  return "Không mở được vault.";
}

function roleText(settings: AppSettings | null): string {
  return settings?.machine_role === "viewer" ? "Chỉ đọc" : "Quản trị";
}
