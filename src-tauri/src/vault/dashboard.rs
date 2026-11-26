use rusqlite::Connection;
use serde::Serialize;

use super::error::VaultError;

const DAY: i64 = 86_400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertLevel {
    Red,
    Yellow,
    Green,
    None,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProviderRow {
    pub provider: String,
    pub service_count: i64,
    pub monthly_cost: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AttentionRow {
    pub label: String,
    pub kind: String,
    pub alert: AlertLevel,
    pub expires_at: i64,
    pub days_remaining: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DiskRow {
    pub label: String,
    pub used_mb: i64,
    pub quota_mb: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Dashboard {
    pub monthly_cost: f64,
    pub active_services: i64,
    pub alert_red: i64,
    pub alert_yellow: i64,
    pub providers: Vec<ProviderRow>,
    pub attention: Vec<AttentionRow>,
    pub email_count: Option<i64>,
    pub disks: Option<Vec<DiskRow>>,
}

pub fn classify_expiry(expires_at: Option<i64>, now: i64) -> AlertLevel {
    let Some(expires_at) = expires_at else {
        return AlertLevel::None;
    };
    let remaining = expires_at.saturating_sub(now);
    if remaining < 7 * DAY {
        AlertLevel::Red
    } else if remaining <= 30 * DAY {
        AlertLevel::Yellow
    } else {
        AlertLevel::Green
    }
}

pub fn summary(conn: &Connection, now: i64, include_admin: bool) -> Result<Dashboard, VaultError> {
    let monthly_cost: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(monthly_cost), 0) FROM services WHERE status = 'active'",
            [],
            |row| row.get(0),
        )
        .map_err(|_| VaultError::Database)?;
    let active_services: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM services WHERE status = 'active'",
            [],
            |row| row.get(0),
        )
        .map_err(|_| VaultError::Database)?;

    let mut attention = Vec::new();
    push_attention(
        conn,
        &mut attention,
        now,
        "SELECT display_name, expires_at FROM services WHERE expires_at IS NOT NULL",
        "service",
    )?;
    push_attention(
        conn,
        &mut attention,
        now,
        "SELECT domain_name, expires_at FROM domains WHERE expires_at IS NOT NULL",
        "domain",
    )?;
    push_attention(
        conn,
        &mut attention,
        now,
        "SELECT COALESCE(issuer, 'SSL'), expires_at FROM ssl_certs WHERE expires_at IS NOT NULL",
        "ssl",
    )?;
    attention.retain(|row| matches!(row.alert, AlertLevel::Red | AlertLevel::Yellow));
    attention.sort_by_key(|row| row.expires_at);

    let alert_red = attention
        .iter()
        .filter(|row| row.alert == AlertLevel::Red)
        .count() as i64;
    let alert_yellow = attention
        .iter()
        .filter(|row| row.alert == AlertLevel::Yellow)
        .count() as i64;

    let mut providers = Vec::new();
    let mut stmt = conn
        .prepare(
            "SELECT provider, COUNT(*), COALESCE(SUM(monthly_cost), 0)
             FROM services WHERE status = 'active'
             GROUP BY provider ORDER BY provider",
        )
        .map_err(|_| VaultError::Database)?;
    let rows = stmt
        .query_map([], |row| {
            Ok(ProviderRow {
                provider: row.get(0)?,
                service_count: row.get(1)?,
                monthly_cost: row.get(2)?,
            })
        })
        .map_err(|_| VaultError::Database)?;
    for row in rows {
        providers.push(row.map_err(|_| VaultError::Database)?);
    }

    let (email_count, disks) = if include_admin {
        let email_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM email_accounts WHERE is_active = 1",
                [],
                |row| row.get(0),
            )
            .map_err(|_| VaultError::Database)?;
        (Some(email_count), Some(disks(conn)?))
    } else {
        (None, None)
    };

    Ok(Dashboard {
        monthly_cost,
        active_services,
        alert_red,
        alert_yellow,
        providers,
        attention,
        email_count,
        disks,
    })
}

fn disks(conn: &Connection) -> Result<Vec<DiskRow>, VaultError> {
    let mut stmt = conn
        .prepare(
            "SELECT services.display_name, cpanel_sync_cache.disk_used_mb, cpanel_sync_cache.disk_quota_mb
             FROM cpanel_sync_cache
             JOIN services ON services.id = cpanel_sync_cache.service_id
             WHERE cpanel_sync_cache.disk_used_mb IS NOT NULL",
        )
        .map_err(|_| VaultError::Database)?;
    let rows = stmt
        .query_map([], |row| {
            Ok(DiskRow {
                label: row.get(0)?,
                used_mb: row.get::<_, Option<i64>>(1)?.unwrap_or(0),
                quota_mb: row.get::<_, Option<i64>>(2)?.unwrap_or(0),
            })
        })
        .map_err(|_| VaultError::Database)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|_| VaultError::Database)?);
    }
    Ok(out)
}

fn push_attention(
    conn: &Connection,
    out: &mut Vec<AttentionRow>,
    now: i64,
    sql: &str,
    kind: &str,
) -> Result<(), VaultError> {
    let mut stmt = conn.prepare(sql).map_err(|_| VaultError::Database)?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<i64>>(1)?))
        })
        .map_err(|_| VaultError::Database)?;
    for row in rows {
        let (label, expires_at) = row.map_err(|_| VaultError::Database)?;
        let Some(expires_at) = expires_at else {
            continue;
        };
        let alert = classify_expiry(Some(expires_at), now);
        out.push(AttentionRow {
            label,
            kind: kind.to_string(),
            alert,
            expires_at,
            days_remaining: (expires_at - now) / DAY,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expiry_thresholds_match_spec() {
        let now = 1_700_000_000;
        assert_eq!(classify_expiry(None, now), AlertLevel::None);
        assert_eq!(classify_expiry(Some(now - DAY), now), AlertLevel::Red);
        assert_eq!(classify_expiry(Some(now + 6 * DAY), now), AlertLevel::Red);
        assert_eq!(classify_expiry(Some(now + 7 * DAY), now), AlertLevel::Yellow);
        assert_eq!(classify_expiry(Some(now + 30 * DAY), now), AlertLevel::Yellow);
        assert_eq!(classify_expiry(Some(now + 31 * DAY), now), AlertLevel::Green);
    }

    #[test]
    fn viewer_summary_omits_email_and_disks() {
        let dir = std::env::temp_dir().join(format!("vipavault-dash-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = super::super::store::VaultStore::new(&dir);
        let open = store
            .create_with_kdf(
                "Vipa",
                "test-password",
                super::super::kdf::KdfParams::fast(),
            )
            .unwrap();
        let now = 1_700_000_000_i64;
        open.connection()
            .unwrap()
            .execute(
                "INSERT INTO services (id, service_type, display_name, provider, provider_type, auth_scheme, expires_at, monthly_cost, status)
                 VALUES ('s1', 'domain', 'vipafishery.com', 'Namecheap', 'directadmin', 'api_token', ?1, 10, 'active')",
                [now + 3 * DAY],
            )
            .unwrap();
        let admin = summary(open.connection().unwrap(), now, true).unwrap();
        assert_eq!(admin.alert_red, 1);
        assert_eq!(admin.monthly_cost, 10.0);
        assert_eq!(admin.email_count, Some(0));
        assert_eq!(admin.disks.as_ref().map(Vec::len), Some(0));
        assert_eq!(admin.providers[0].provider, "Namecheap");

        let viewer = summary(open.connection().unwrap(), now, false).unwrap();
        assert!(viewer.email_count.is_none());
        assert!(viewer.disks.is_none());
        assert_eq!(viewer.attention[0].alert, AlertLevel::Red);
        open.lock().unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }
}
