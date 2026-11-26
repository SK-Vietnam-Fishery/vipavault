# Execution plan — 0.1.0 through 0.4.0

> **Status:** ACTIVE execution plan as of 2026-11-26.
> **Supersedes for this run:** `.context/planning/AGENT_AUTOMATION_PLAN.md` (historical 0.1.0 DAG) and the AUTO→MANUAL stop in `.context/planning/FOUNDATION_WORKFLOW.md`.
> **Does not supersede:** `AGENTS.md` security rules, `docs/vipavault-spec.md`, `RESOLVED_ACTIVE` tensions, or approved decision records.
> **Human instruction:** analyze the prompt, replace the plan, then implement 0.1.0→0.4.0 in order. Tests after each slice. Local commits, no push.

---

## 1. What this prompt changed

The previous plan (`.context/planning/AGENT_AUTOMATION_PLAN.md`, snapshot 2026-06-18) is a 0.1.0 foundation DAG. It tells the agent to stop at S8, refuse work outside `Active Execution: (awaiting activation) 0.1.1`, and write a failing test before code. `FOUNDATION_WORKFLOW.md` switches the agent to MANUAL at 0.2.0 so it does not run the product DAG by itself.

This prompt is a constraint on **how** the work is done:

| Previous plan | This plan |
|---|---|
| Stop after 0.1.0 until a human activates 0.1.1 | Human expanded scope through **0.4.0 inclusive**, in order. That is the confirmation `MILESTONES.md` allows. |
| RED test before implementation | **Test after** the slice’s code. Recorded as a LOW open tension. `AGENTS.md` TDD stays the default **after** 0.4.0 unless a human extends the tension. |
| One automation file, TDD loop | A saved planning note exists **before** each coding slice. |
| No Rust convention document | `.context/CONVENTION.md` lands in its own commit before feature Rust. Placement follows skvn-marine (convention doc in `.context/`, AGENTS only points at it). |
| Boot-panel UI only; no design system | Minimalism note is written **before** any new UI. UI after that note only. |
| Commit at the end of a foundation slice | One concern per commit, local only, no secrets, no `.local/`, no unrelated dirty files. |

0.1.0 product code is already done (2026-06-18). This plan does **not** rebuild the Tauri/React baseline. 0.1.0 work left is governance only: this file, the Rust convention, and the tension record.

---

## 2. Conflict with the old plan

1. **TDD order.** `AGENT_AUTOMATION_PLAN.md` §1.4 and `AGENTS.md` §4 say failing test first. This execution writes the slice, then its tests, then runs them. LOW tension `test_after_execution` in `.context/TENSIONS_OPEN.md`. Do not delete the AGENTS.md rule.
2. **Scope stop.** Old plan §5 and §7 forbid 0.1.1+ until `Active Execution` changes. The human message is the explicit expansion through 0.4.0. Update `MILESTONES.md` only when a version’s exit criteria pass, in a separate `context` commit.
3. **MANUAL mode.** `FOUNDATION_WORKFLOW.md` §1 says the agent does not auto-run from 0.2.0. This session is an explicit run through 0.4.0. It does not flip the repo to permanent AUTO.
4. **Login copy in `MILESTONES.md` 0.3.0.** The line “Login UI has no email field” loses to `RESOLVED_ACTIVE` `operator_email` and `docs/technical-decisions.md` §3.1. The email row is a display label (first run: input + regex). The master password is the only unlock secret.
5. **Idle lock.** `VAULT.md` names idle timeout. No duration is locked. 0.1.1 locks only when the user locks (or the process drops the session). LOW tension `idle_lock_deferred`.
6. **Blank questionnaire** (0.1.1–0.4.0). Not a license to invent product policy. Assumptions in §4 follow spec and locked decisions. They are not new `RESOLVED_ACTIVE` entries.
7. **`Cargo.lock`.** Gitignored today. Questionnaire Q-0.1.0-009 is blank. Do not edit `.gitignore` (unrelated dirty work) and do not commit a lockfile.
8. **Dirty tree at plan time (do not stage):** `.gitignore`, `docs/design/Logo/*`, `docs/design/uiwireframes.md`, `docs/ideations/`. Wireframes may be read. They are not this plan’s commits.

---

## 3. Locked decisions (do not reopen)

From `.context/TENSIONS_ACTIVE.md` and `.context/decisions/`:

- SQLCipher file `.hvault`, AES-256-GCM, key from Argon2id. Not KeePass/KDBX. Not plain SQLite. Not field-level AES as the vault.
- Manual sync, hard limit 1 / 10 minutes / service. No auto-sync.
- V1 providers: `cpanel` and `directadmin` only. No Plesk. No M365/Google implementation. OAuth rows never go in `service_credentials`.
- Per-machine `machine_role` (`admin` \| `viewer`) and `sync_enabled` in `app_settings.json`. No user accounts. No Share Package.
- `operator_email` is plaintext display text in `app_settings.json`. Regex format on set. `whoami` fallback. Not an unlock factor.
- cPanel calls use an API token, never the panel main password. No credential logs. Keys cleared with `zeroize()`, not `drop()` alone.
- Viewer cannot write. `sync_enabled = false` blocks provider API calls.
- Do not hardcode `"cpanel"` in business logic. The routing table may match `provider_type` because that match **is** the table.
- Confuse strings are not stored. Out of scope until 0.10.0.
- Spec wins over migrations and code. Do not edit `docs/vipavault-spec.md`. A required spec change is a HIGH tension and a `HANDSHAKE_<timestamp>.md`, and that slice stops.

---

## 4. Execution assumptions (questionnaire still blank)

These keep the slice inside spec. A human can override them later without treating them as closed tensions.

| Topic | Assumption |
|---|---|
| SQLCipher crate | `rusqlite` with `bundled-sqlcipher-vendored-openssl` so tests do not need a system SQLCipher. |
| Argon2id | Spec: salt 32 bytes, memory 64 MiB (65536 KiB), iterations 3, parallelism 1 (spec omits parallelism). Output 32 bytes. Commands always use these params. |
| Fast KDF | `#[cfg(test)]` helper may use a weaker KDF **stored in the file header** so most tests stay short. One test asserts the production constants. Open always uses the header, not a global shortcut. |
| `.hvault` layout | 80-byte plaintext header (`VIPAVAULT` magic, version, salt, KDF params) + SQLCipher payload. Salt travels with the file so a copied `.hvault` still unlocks. Header is not secret. |
| Password policy | Reject empty only. No complexity rules (none are locked). |
| Wrong password | One error code. No lockout counter (wireframe + Argon2 cost). No timing assertion. |
| Profiles | `~/.vipavault/profiles.json` (or `VIPAVAULT_DATA_DIR`): `id`, `display_name`, `hvault_path`, `created_at`. No avatar. One open session. Switch = lock, then unlock. |
| `app_settings.json` | Same data dir, **outside** the `.hvault` bytes. Missing file → `admin` + `sync_enabled: true` (first machine). Invalid role → fail closed (viewer, sync off). No IPC to change `machine_role`. |
| IDs | UUID v4 text primary keys. |
| `sync_status` | On `email_accounts` in migration 001: `local_only` \| `pending_sync` \| `synced` \| `sync_error`. Not a spec edit; SIMPLE V1 milestone delta. |
| OAuth table | Not created in V1. |
| Idle lock | Deferred. |
| Dashboard sync button | Not in 0.4.0. Provider refresh is 0.8.0. Dashboard reads local rows only. |
| Currency label | Wireframe uses `₫`. Display format only; spec column stays `REAL`. |
| Package version | Stay `0.1.0` until a release milestone. Milestone ids are execution ids, not the crate version. |

---

## 5. Non-goals (every version)

- OAuth flow, `oauth_credentials` runtime, M365, Google Workspace, Plesk.
- Auto-sync, background timers, provider HTTP, cPanel main password.
- Plain SQLite as the vault file. `drop()` as a substitute for `zeroize()`.
- Logging passwords, tokens, derived keys, or SQL that contains a key.
- `service_credentials` for OAuth. Hardcoded `"cpanel"` in dashboard/sync/business code.
- Viewer write paths. Provider API when `sync_enabled = false`.
- `workspace_members`, email allowlist, Share Package, PIN unlock, `actor_email`.
- User-account authentication. KeePass/KDBX backend.
- Editing `docs/vipavault-spec.md`.
- Push, PR, git config changes, `--no-verify`, committing `.local/`, `.env`, real `.hvault`, or the dirty files in §2.8.

---

## 6. Process for every coding slice

```text
planning note on disk
  → implement
  → tests for that slice (after the code)
  → cargo test and/or npm test (commands in .local/ENVIRONMENT.md, via WSL)
  → context-gen build . --quiet when Rust/TS structure changed
  → git commit (that slice only)
```

Toolchain (do not install Node or Rust into the repo):

```text
CARGO_TEST_CMD=wsl -d Debian -- bash -lc "cd /mnt/d/Github/vipavault/src-tauri && /home/shinkuro/.cargo/bin/cargo test"
NPM_TEST_CMD=wsl -d Debian -- bash -lc ". /home/shinkuro/.nvm/nvm.sh && nvm use 24 && cd /mnt/d/Github/vipavault && npm test"
CONTEXT_GEN_BUILD_CMD=wsl -d Debian -- bash -lc "cd /mnt/d/Github/vipavault && /home/shinkuro/.local/bin/context-gen build . --quiet"
```

UI check: Vitest + Testing Library. Tauri webview is not hosted by the IDE browser. Vite dev is only a smoke render if invoke is not required. Say what was not verified.

Commit footer (agent commits in this repo):

```text
Grok AI Agent working using https://github.com/WhySchools/context-mapping
```

---

## 7. Governance sources adapted from skvn-marine

Read, not copied:

| skvn-marine file | What VipaVault takes |
|---|---|
| `AGENTS.md` §“Cách đọc convention” | Convention lives in `.context/CONVENTION.md`. AGENTS stays the project contract and only points at it. |
| `.context/README.md` | Flat governance files, `modules/`, `planning/`, `decisions/`. VipaVault already matches this. |
| `.context/CONVENTION.md` | Shape only: MUST / SHOULD / NEVER, short routing, no linear dump into AGENTS. **Content is Rust/Tauri, not WordPress.** |
| `.context/planning/` numbered plans | One active execution plan file per instructed range. VipaVault keeps its existing unnumbered names; this file is the range plan. |

Not taken: WordPress/PHP/Gutenberg rules, marine PITFALL digest, theme/plugin deploy, marine secrets, marine design tokens (none exist for “minimalism”).

---

## 8. Versions

### 0.1.0 — Project Foundation

**Outcome (already done):** Tauri 2 + Rust + React + Vitest baseline, `build_app()`, `app_status`, context-gen files. No vault crypto.

**Remaining slices:**

| Slice | Commit intent | Planning already / to save | Tests | UI |
|---|---|---|---|---|
| G0 | `docs(planning): replace execution plan through 0.4.0` — this file + supersede banners | This file is the artifact | None | None |
| G1 | `docs(convention): add Rust conventions for the vault crate` — `.context/CONVENTION.md` + README/GLOBAL pointer | This file §7 | None | None |
| G2 | `context(tensions): record test-after and deferred idle lock` | This file §2 | None | None |

**Non-goals:** Re-scaffold the app. OAuth. SQLite. Product UI.

**Status target:** done for product; governance commits above close the gap.

---

### 0.1.1 — Vault Core

**Outcome:** Create, open, and lock a `.hvault`. Argon2id → SQLCipher. Master password never stored. Profiles outside the file. Manual lock zeroizes the derived key. Minimal unlock/create UI. No credential browsing. No operator-email row yet (that is 0.3.0).

**Planning artifact before code:** `.context/planning/slices/0.1.1-vault-lifecycle.md` (header layout, KDF, session write-back, error codes).

| Slice | Commit intent | Areas | Why split | Tests after code |
|---|---|---|---|---|
| S1 | `feat(vault): open and lock SQLCipher vault files [0.1.1-S1]` | `src-tauri/src/vault/`, `Cargo.toml`, `VAULT.md`, slice note | Crypto and file format stay blamable without IPC | `cargo test` vault: round-trip, wrong password → one error, header magic, password absent from profiles and file, `zeroize` clears key, production KDF constants |
| S2 | `feat(commands): vault create open lock IPC [0.1.1-S2]` | `commands/`, `lib.rs`, `build.rs`, permissions, `COMMANDS.md` | IPC surface changes separately from crypto | `cargo test` command guards: empty password code, no password in error text |
| D0 | `docs(design): minimalism tokens before product UI` | `.context/planning/DESIGN_SYSTEM_MINIMALISM.md` | Must exist before S3 | None |
| S3 | `feat(ui): minimal vault unlock and create flow [0.1.1-S3]` | `src/` unlock screen, tokens applied, `FRONTEND.md` | UI blames apart from Rust | `npm test`: create vs unlock, empty password, selector when ≥2 profiles |
| M1 | `context(milestones): mark 0.1.1 vault core done` | `MILESTONES.md` | Status is not product code | `context-gen check-consistency` if required |

**UI:** One quiet card. Vault name, password, primary action. No dashboard, no email field, no charts. Tokens from D0.

**Exit:** New vault creates, opens, locks, reopens. Second profile selects explicitly. Tests above pass.

---

### 0.2.0 — Data Model & Migrations

**Outcome:** Unlocked vault migrates to V1 tables from spec §4, plus `email_accounts.sync_status`, without `workspace_members` and without `oauth_credentials`. Routing table can say which credential table a pair belongs to, and V1 skips unknown / Phase 2 providers. No HTTP.

**Planning artifact:** `.context/planning/slices/0.2.0-v1-schema.md`

| Slice | Commit intent | Areas | Why split | Tests after |
|---|---|---|---|---|
| S1 | `feat(vault): migrate V1 schema on unlock [0.2.0-S1]` | `migrations/001_v1_schema.sql`, vault migrate, slice note | Schema is the milestone boundary | `cargo test`: tables exist, no `workspace_members`, no `oauth_credentials`, `sync_status` default, second open does not duplicate version |
| S2 | `feat(providers): route auth schemes without calling APIs [0.2.0-S2]` | `providers/routing.rs`, `PROVIDERS.md` | Routing policy is not SQL | `cargo test`: cpanel/directadmin → `service_credentials`; m365/google → not `service_credentials` and V1 skip; unknown → skip |
| M2 | `context(milestones): mark 0.2.0 schema done` | `MILESTONES.md` | | |

**UI:** None.

**Exit:** Empty vault reaches V1 schema. OAuth is not a runtime table.

---

### 0.3.0 — App Shell & Roles

**Outcome:** Same binary runs as admin or viewer. Login order: vault name → operator email label (input only on first set) → master password. Write IPC and UI actions are rejected for viewer. Provider-API guard fails when `sync_enabled` is false. No in-app role editor. No Share wizard.

**Planning artifact:** `.context/planning/slices/0.3.0-shell-roles.md`

| Slice | Commit intent | Areas | Why split | Tests after |
|---|---|---|---|---|
| S1 | `feat(app): per-machine settings and role guards [0.3.0-S1]` | settings module, commands `get_app_settings` / `set_operator_email`, `APP.md`, `COMMANDS.md` | Policy before presentation | `cargo test`: regex reject, whoami label when unset, viewer write denied, sync off denies provider guard, email not required to unlock |
| S2 | `feat(ui): admin and viewer shell [0.3.0-S2]` | shell, login rows, lock, role badge, `FRONTEND.md` | UI | `npm test`: first-run email input; later a label; password is the only secret field; viewer has no write button; sync-off has no provider action |
| M3 | `context(milestones): mark 0.3.0 shell done` | `MILESTONES.md` | | |

**UI:** Shell from the wireframe’s information order, visual rules from the minimalism note. Sidebar only lists screens that exist (overview placeholder until 0.4.0). Viewer badge uses text, not color alone. Email nav is absent until email milestones.

**Exit:** Viewer cannot write via UI or command helper. Copied vault does not require an allowlist.

---

### 0.4.0 — Dashboard Slice

**Outcome:** After unlock, overview shows local monthly cost, active service count, expiry alerts, provider breakdown. Admin also sees local email count and disk rows from `cpanel_sync_cache` if present. Viewer does not see those admin blocks or any write control. No network sync.

**Planning artifact:** `.context/planning/slices/0.4.0-dashboard.md`

| Slice | Commit intent | Areas | Why split | Tests after |
|---|---|---|---|---|
| S1 | `feat(dashboard): local summary and expiry alerts [0.4.0-S1]` | `vault/dashboard.rs`, command, slice note | Query rules before layout | `cargo test`: red `< 7` days, yellow `7–30`, green after; expired is red; viewer DTO omits email count and disks |
| S2 | `feat(ui): minimal local dashboard [0.4.0-S2]` | dashboard view | UI | `npm test`: thresholds render with text labels; viewer has no write/sync button; empty vault has an empty state |
| M4 | `context(milestones): mark 0.4.0 dashboard done` | `MILESTONES.md` — `Active Execution` becomes awaiting 0.5.0 | | `npm test` + `cargo test` |

**UI:** Stacked cards and a list. One amber/yellow and one red semantic color. No chart library, no gradient, no sync button.

**Exit:** Unlock then a dashboard from local rows. `cargo test` and `npm test` pass.

---

## 9. Stop conditions

- HIGH tension or a spec change: write `HANDSHAKE_<timestamp>.md`, stop **that** slice, continue only slices that do not depend on it.
- `[manual]` placeholder (`_Chưa có ghi chú._` or `<!-- Viết tại đây -->`): stop feature work on that module. None were present when this plan was written.
- A slice still failing verification after the defect is understood: stop and report the next slice. Do not commit a red tree.
- Do not stage unrelated dirty files.

---

## 10. Suggested commit order

```text
G0 plan → G1 convention → G2 tensions
→ 0.1.1 S1 → S2 → D0 design note → S3 → M1
→ 0.2.0 S1 → S2 → M2
→ 0.3.0 S1 → S2 → M3
→ 0.4.0 S1 → S2 → M4
```

Quality beats a broken 0.4.0. If the session ends early, the next slice is the first row above that has no commit.
