use rusqlite::Connection;

use super::error::VaultError;

const VERSION: &str = "001";
const SQL: &str = include_str!("../../migrations/001_v1_schema.sql");

pub fn apply(conn: &Connection) -> Result<(), VaultError> {
    let applied: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM schema_migrations WHERE version = ?1",
            [VERSION],
            |row| row.get(0),
        )
        .map_err(|_| VaultError::Database)?;
    if applied > 0 {
        return Ok(());
    }
    conn.execute_batch(SQL).map_err(|_| VaultError::Database)?;
    conn.execute(
        "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, unixepoch())",
        [VERSION],
    )
    .map_err(|_| VaultError::Database)?;
    Ok(())
}
