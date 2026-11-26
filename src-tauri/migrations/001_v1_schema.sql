-- V1 tables from docs/vipavault-spec.md §4.
-- email_accounts.sync_status is the SIMPLE V1 milestone addition.
-- No workspace_members. No oauth_credentials.

CREATE TABLE services (
    id              TEXT PRIMARY KEY,
    service_type    TEXT NOT NULL,
    display_name    TEXT NOT NULL,
    provider        TEXT NOT NULL,
    provider_type   TEXT NOT NULL DEFAULT 'cpanel',
    auth_scheme     TEXT NOT NULL DEFAULT 'api_token',
    portal_url      TEXT,
    server_ip       TEXT,
    nameservers     TEXT,
    package_name    TEXT,
    domain_primary  TEXT,
    expires_at      INTEGER,
    auto_renew      INTEGER DEFAULT 0,
    monthly_cost    REAL,
    status          TEXT DEFAULT 'active',
    notes           TEXT,
    created_at      INTEGER DEFAULT (unixepoch()),
    updated_at      INTEGER DEFAULT (unixepoch())
);

CREATE TABLE service_credentials (
    id              TEXT PRIMARY KEY,
    service_id      TEXT NOT NULL REFERENCES services(id),
    label           TEXT NOT NULL,
    username        TEXT NOT NULL,
    password        TEXT NOT NULL,
    credential_type TEXT DEFAULT 'panel',
    notes           TEXT,
    last_used_at    INTEGER,
    created_at      INTEGER DEFAULT (unixepoch())
);

CREATE TABLE email_accounts (
    id              TEXT PRIMARY KEY,
    service_id      TEXT NOT NULL REFERENCES services(id),
    email_address   TEXT NOT NULL,
    display_name    TEXT,
    department      TEXT,
    password        TEXT NOT NULL,
    quota_mb        INTEGER DEFAULT 500,
    is_active       INTEGER DEFAULT 1,
    must_change_password INTEGER DEFAULT 1,
    last_reset_at   INTEGER,
    sync_status     TEXT NOT NULL DEFAULT 'local_only',
    created_at      INTEGER DEFAULT (unixepoch()),
    updated_at      INTEGER DEFAULT (unixepoch()),
    UNIQUE(service_id, email_address)
);

CREATE TABLE domains (
    id              TEXT PRIMARY KEY,
    service_id      TEXT REFERENCES services(id),
    domain_name     TEXT NOT NULL UNIQUE,
    registrar       TEXT,
    registrar_url   TEXT,
    expires_at      INTEGER,
    auto_renew      INTEGER DEFAULT 0,
    notes           TEXT,
    created_at      INTEGER DEFAULT (unixepoch())
);

CREATE TABLE ssl_certs (
    id              TEXT PRIMARY KEY,
    domain_id       TEXT REFERENCES domains(id),
    issuer          TEXT,
    expires_at      INTEGER,
    notes           TEXT,
    created_at      INTEGER DEFAULT (unixepoch())
);

CREATE TABLE activity_log (
    id              TEXT PRIMARY KEY,
    entity_type     TEXT NOT NULL,
    entity_id       TEXT NOT NULL,
    action          TEXT NOT NULL,
    actor_note      TEXT,
    old_value_hint  TEXT,
    new_value_hint  TEXT,
    confuse_used    TEXT,
    created_at      INTEGER DEFAULT (unixepoch())
);

CREATE TABLE cpanel_sync_cache (
    id              TEXT PRIMARY KEY,
    service_id      TEXT NOT NULL REFERENCES services(id),
    last_synced_at  INTEGER,
    email_count     INTEGER,
    disk_used_mb    INTEGER,
    disk_quota_mb   INTEGER,
    sync_status     TEXT DEFAULT 'never',
    error_msg       TEXT
);

CREATE TABLE app_settings (
    key             TEXT PRIMARY KEY,
    value           TEXT NOT NULL
);
