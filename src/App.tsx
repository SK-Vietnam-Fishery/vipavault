import { FormEvent, useEffect, useState } from "react";

import type { Profile, VaultClient } from "./api/types";

type Phase = "loading" | "form" | "open";

export function App({ client }: { client: VaultClient }) {
  const [phase, setPhase] = useState<Phase>("loading");
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [selectedId, setSelectedId] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState("");
  const [openName, setOpenName] = useState("");

  useEffect(() => {
    let cancelled = false;
    client
      .listProfiles()
      .then((rows) => {
        if (cancelled) {
          return;
        }
        setProfiles(rows);
        setSelectedId(rows[0]?.id ?? "");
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
      const profile =
        profiles.length === 0
          ? await client.createVault(displayName.trim(), password)
          : await client.openVault(selectedId, password);
      setPassword("");
      setOpenName(profile.display_name);
      setPhase("open");
    } catch (caught) {
      setError(messageFor(caught));
    }
  }

  async function onLock() {
    await client.lockVault();
    setOpenName("");
    setPhase("form");
  }

  return (
    <main className="app-shell">
      <section className="card" aria-labelledby="app-title">
        <h1 id="app-title">VipaVault</h1>
        {phase === "loading" ? <p className="muted">Đang đọc vault…</p> : null}
        {phase === "open" ? (
          <div>
            <p>
              Đã mở <strong data-testid="open-vault-name">{openName}</strong>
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
  return "Không mở được vault.";
}
