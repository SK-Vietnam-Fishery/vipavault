use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::Zeroize;

use super::error::VaultError;
use super::format::{self, Header};
use super::kdf::{self, DerivedKey, KdfParams};

const SCHEMA_BOOTSTRAP: &str = "
CREATE TABLE IF NOT EXISTS schema_migrations (
    version TEXT PRIMARY KEY,
    applied_at INTEGER NOT NULL
);
";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub display_name: String,
    pub hvault_path: String,
    pub created_at: i64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct ProfileFile {
    profiles: Vec<Profile>,
}

pub struct VaultStore {
    data_dir: PathBuf,
}

impl VaultStore {
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
        }
    }

    pub fn list_profiles(&self) -> Result<Vec<Profile>, VaultError> {
        Ok(self.read_profiles()?.profiles)
    }

    pub fn create(&self, display_name: &str, password: &str) -> Result<OpenVault, VaultError> {
        self.open_new(display_name, password, KdfParams::production())
    }

    #[cfg(test)]
    pub(crate) fn create_with_kdf(
        &self,
        display_name: &str,
        password: &str,
        params: KdfParams,
    ) -> Result<OpenVault, VaultError> {
        self.open_new(display_name, password, params)
    }

    fn open_new(
        &self,
        display_name: &str,
        password: &str,
        params: KdfParams,
    ) -> Result<OpenVault, VaultError> {
        let display_name = display_name.trim();
        if display_name.is_empty() {
            return Err(VaultError::EmptyDisplayName);
        }
        if password.is_empty() {
            return Err(VaultError::EmptyPassword);
        }

        fs::create_dir_all(&self.data_dir).map_err(|_| VaultError::Io)?;
        fs::create_dir_all(self.data_dir.join("sessions")).map_err(|_| VaultError::Io)?;

        let id = Uuid::new_v4().to_string();
        let hvault_path = self.data_dir.join(format!("{id}.hvault"));
        let session_path = self.data_dir.join("sessions").join(format!("{id}.db"));
        let salt = kdf::random_salt()?;
        let header = Header { salt, params };
        let key = DerivedKey::derive(password, &salt, params)?;

        let conn = open_keyed(&session_path, &key)?;
        conn.execute_batch(SCHEMA_BOOTSTRAP)
            .map_err(|_| VaultError::Database)?;
        super::migrate::apply(&conn)?;

        let profile = Profile {
            id,
            display_name: display_name.to_string(),
            hvault_path: hvault_path.to_string_lossy().into_owned(),
            created_at: now_unix(),
        };

        let mut open = OpenVault {
            conn: Some(conn),
            key,
            header,
            hvault_path,
            session_path,
            profile: profile.clone(),
        };
        if let Err(error) = open.save() {
            let _ = fs::remove_file(&open.hvault_path);
            let _ = fs::remove_file(&open.session_path);
            return Err(error);
        }

        let mut profiles = self.read_profiles()?;
        profiles.profiles.push(profile);
        if let Err(error) = self.write_profiles(&profiles) {
            let _ = fs::remove_file(&open.hvault_path);
            return Err(error);
        }
        Ok(open)
    }

    pub fn open(&self, profile_id: &str, password: &str) -> Result<OpenVault, VaultError> {
        if password.is_empty() {
            return Err(VaultError::EmptyPassword);
        }
        let profile = self
            .read_profiles()?
            .profiles
            .into_iter()
            .find(|profile| profile.id == profile_id)
            .ok_or(VaultError::ProfileNotFound)?;
        let hvault_path = PathBuf::from(&profile.hvault_path);
        let bytes = fs::read(&hvault_path).map_err(|_| VaultError::Io)?;
        let (header, payload) = format::decode(&bytes)?;
        if format::looks_like_plaintext_sqlite(payload) {
            return Err(VaultError::InvalidFormat);
        }

        fs::create_dir_all(self.data_dir.join("sessions")).map_err(|_| VaultError::Io)?;
        let session_path = self
            .data_dir
            .join("sessions")
            .join(format!("{profile_id}.db"));
        write_private(&session_path, payload)?;
        let key = DerivedKey::derive(password, &header.salt, header.params)?;
        let conn = match open_keyed(&session_path, &key) {
            Ok(conn) => conn,
            Err(error) => {
                let _ = fs::remove_file(&session_path);
                return Err(error);
            }
        };
        if let Err(error) = super::migrate::apply(&conn) {
            let _ = fs::remove_file(&session_path);
            return Err(error);
        }

        let mut open = OpenVault {
            conn: Some(conn),
            key,
            header,
            hvault_path,
            session_path,
            profile,
        };
        open.save()?;
        Ok(open)
    }

    fn profiles_path(&self) -> PathBuf {
        self.data_dir.join("profiles.json")
    }

    fn read_profiles(&self) -> Result<ProfileFile, VaultError> {
        let path = self.profiles_path();
        if !path.exists() {
            return Ok(ProfileFile::default());
        }
        let text = fs::read_to_string(path).map_err(|_| VaultError::Io)?;
        serde_json::from_str(&text).map_err(|_| VaultError::InvalidFormat)
    }

    fn write_profiles(&self, profiles: &ProfileFile) -> Result<(), VaultError> {
        let text = serde_json::to_string_pretty(profiles).map_err(|_| VaultError::Io)?;
        write_private(&self.profiles_path(), text.as_bytes())
    }
}

pub struct OpenVault {
    conn: Option<Connection>,
    key: DerivedKey,
    header: Header,
    hvault_path: PathBuf,
    session_path: PathBuf,
    profile: Profile,
}

impl std::fmt::Debug for OpenVault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OpenVault")
            .field("profile_id", &self.profile.id)
            .finish_non_exhaustive()
    }
}

impl OpenVault {
    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    pub fn connection(&self) -> Result<&Connection, VaultError> {
        self.conn.as_ref().ok_or(VaultError::Database)
    }

    pub fn save(&mut self) -> Result<(), VaultError> {
        self.write_canonical()?;
        self.reopen()?;
        Ok(())
    }

    pub fn lock(mut self) -> Result<(), VaultError> {
        let result = self.write_canonical();
        self.key.zeroize();
        self.conn.take();
        remove_session(&self.session_path);
        result
    }

    fn write_canonical(&mut self) -> Result<(), VaultError> {
        let conn = self.conn.as_ref().ok_or(VaultError::Database)?;
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(|_| VaultError::Database)?;
        self.conn.take();
        let payload = fs::read(&self.session_path).map_err(|_| VaultError::Io)?;
        if payload.len() < 16 || format::looks_like_plaintext_sqlite(&payload) {
            return Err(VaultError::Database);
        }
        write_private(&self.hvault_path, &format::wrap(&self.header, &payload))
    }

    fn reopen(&mut self) -> Result<(), VaultError> {
        self.conn = Some(open_keyed(&self.session_path, &self.key)?);
        Ok(())
    }
}

impl Drop for OpenVault {
    fn drop(&mut self) {
        if self.conn.is_some() {
            let _ = self.write_canonical();
        }
        self.key.zeroize();
        self.conn.take();
        remove_session(&self.session_path);
    }
}

fn open_keyed(path: &Path, key: &DerivedKey) -> Result<Connection, VaultError> {
    let conn = Connection::open(path).map_err(|_| VaultError::Database)?;
    let pragma = kdf::encode_hex(&key.0);
    let statement = zeroize::Zeroizing::new(format!("PRAGMA key = \"x'{}'\";", pragma.as_str()));
    conn.execute_batch(&statement)
        .map_err(|_| VaultError::Database)?;
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |row| {
        row.get::<_, i64>(0)
    })
    .map_err(|_| VaultError::UnlockFailed)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|_| VaultError::Database)?;
    let _ = conn.execute_batch("PRAGMA journal_mode = WAL;");
    Ok(conn)
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| VaultError::Io)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(|_| VaultError::Io)?;
    restrict(&tmp);
    if path.exists() {
        fs::remove_file(path).map_err(|_| VaultError::Io)?;
    }
    fs::rename(&tmp, path).map_err(|_| VaultError::Io)?;
    restrict(path);
    Ok(())
}

fn restrict(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    let _ = path;
}

fn remove_session(path: &Path) {
    let _ = fs::remove_file(path);
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut sidecar = path.as_os_str().to_os_string();
        sidecar.push(suffix);
        let _ = fs::remove_file(sidecar);
    }
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store() -> (PathBuf, VaultStore) {
        let dir = std::env::temp_dir().join(format!("vipavault-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        (dir.clone(), VaultStore::new(dir))
    }

    #[test]
    fn production_kdf_params_match_spec() {
        let params = KdfParams::production();
        assert_eq!(params.memory_kib, 64 * 1024);
        assert_eq!(params.iterations, 3);
        assert_eq!(params.parallelism, 1);
    }

    #[test]
    fn derived_key_zeroize_clears_bytes() {
        let mut key = DerivedKey([0xab; 32]);
        key.zeroize();
        assert_eq!(key.0, [0u8; 32]);
    }

    #[test]
    fn create_open_lock_round_trip() {
        let (dir, store) = temp_store();
        let open = store
            .create_with_kdf("Vipa", "test-password", KdfParams::fast())
            .unwrap();
        open.connection()
            .unwrap()
            .pragma_update(None, "user_version", 4)
            .unwrap();
        let id = open.profile().id.clone();
        open.lock().unwrap();

        let reopened = store.open(&id, "test-password").unwrap();
        let version: i64 = reopened
            .connection()
            .unwrap()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 4);
        reopened.lock().unwrap();
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn wrong_passwords_share_one_error() {
        let (dir, store) = temp_store();
        let open = store
            .create_with_kdf("Vipa", "test-password", KdfParams::fast())
            .unwrap();
        let id = open.profile().id.clone();
        open.lock().unwrap();

        assert_eq!(
            store.open(&id, "nope").unwrap_err(),
            VaultError::UnlockFailed
        );
        assert_eq!(
            store.open(&id, "still-nope").unwrap_err(),
            VaultError::UnlockFailed
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn wrapped_file_hides_password_and_plaintext_sqlite() {
        let (dir, store) = temp_store();
        let password = "correct-horse-battery";
        let open = store
            .create_with_kdf("Vipa", password, KdfParams::fast())
            .unwrap();
        let path = PathBuf::from(&open.profile().hvault_path);
        open.lock().unwrap();

        let bytes = fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"VIPAVAULT"));
        assert!(!bytes.windows(password.len()).any(|window| window == password.as_bytes()));
        assert!(!format::looks_like_plaintext_sqlite(&bytes[format::HEADER_LEN..]));
        let profiles = fs::read_to_string(dir.join("profiles.json")).unwrap();
        assert!(!profiles.contains(password));
        assert!(!profiles.contains("password"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn plain_sqlite_header_is_rejected() {
        let (dir, store) = temp_store();
        let open = store
            .create_with_kdf("Vipa", "test-password", KdfParams::fast())
            .unwrap();
        let id = open.profile().id.clone();
        let path = PathBuf::from(&open.profile().hvault_path);
        open.lock().unwrap();

        let mut bytes = fs::read(&path).unwrap();
        bytes[format::HEADER_LEN..format::HEADER_LEN + 16]
            .copy_from_slice(b"SQLite format 3\0");
        fs::write(&path, bytes).unwrap();
        assert_eq!(
            store.open(&id, "test-password").unwrap_err(),
            VaultError::InvalidFormat
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn empty_password_and_name_fail_before_kdf() {
        let (dir, store) = temp_store();
        assert_eq!(
            store.create("Vipa", "").unwrap_err(),
            VaultError::EmptyPassword
        );
        assert_eq!(
            store
                .create_with_kdf("  ", "test-password", KdfParams::fast())
                .unwrap_err(),
            VaultError::EmptyDisplayName
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn two_profiles_open_the_selected_vault() {
        let (dir, store) = temp_store();
        let first = store
            .create_with_kdf("Fishery", "test-password", KdfParams::fast())
            .unwrap();
        first
            .connection()
            .unwrap()
            .pragma_update(None, "user_version", 1)
            .unwrap();
        let first_id = first.profile().id.clone();
        first.lock().unwrap();

        let second = store
            .create_with_kdf("Trading", "test-password", KdfParams::fast())
            .unwrap();
        second
            .connection()
            .unwrap()
            .pragma_update(None, "user_version", 2)
            .unwrap();
        let second_id = second.profile().id.clone();
        second.lock().unwrap();

        assert_eq!(store.list_profiles().unwrap().len(), 2);
        let opened = store.open(&second_id, "test-password").unwrap();
        let version: i64 = opened
            .connection()
            .unwrap()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 2);
        opened.lock().unwrap();
        let opened = store.open(&first_id, "test-password").unwrap();
        let version: i64 = opened
            .connection()
            .unwrap()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 1);
        opened.lock().unwrap();
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn production_params_round_trip_once() {
        let (dir, store) = temp_store();
        let open = store.create("Vipa", "test-password-production").unwrap();
        let id = open.profile().id.clone();
        open.lock().unwrap();
        let reopened = store.open(&id, "test-password-production").unwrap();
        assert_eq!(reopened.profile().display_name, "Vipa");
        reopened.lock().unwrap();
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn v1_schema_applies_once() {
        let (dir, store) = temp_store();
        let open = store
            .create_with_kdf("Vipa", "test-password", KdfParams::fast())
            .unwrap();
        assert_schema(open.connection().unwrap());
        let id = open.profile().id.clone();
        open.lock().unwrap();

        let again = store.open(&id, "test-password").unwrap();
        let versions: i64 = again
            .connection()
            .unwrap()
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| row.get(0))
            .unwrap();
        assert_eq!(versions, 1);
        again.lock().unwrap();
        let _ = fs::remove_dir_all(dir);
    }

    fn assert_schema(conn: &rusqlite::Connection) {
        let mut names = Vec::new();
        let mut stmt = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
            .unwrap();
        let rows = stmt.query_map([], |row| row.get::<_, String>(0)).unwrap();
        for name in rows {
            names.push(name.unwrap());
        }
        for required in [
            "services",
            "service_credentials",
            "email_accounts",
            "domains",
            "ssl_certs",
            "activity_log",
            "cpanel_sync_cache",
            "app_settings",
        ] {
            assert!(names.iter().any(|name| name == required), "{required}");
        }
        assert!(!names.iter().any(|name| name == "workspace_members"));
        assert!(!names.iter().any(|name| name == "oauth_credentials"));

        conn.execute(
            "INSERT INTO services (id, service_type, display_name, provider, provider_type, auth_scheme)
             VALUES ('s1', 'web_hosting', 'Host', 'Namecheap', 'cpanel', 'api_token')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO email_accounts (id, service_id, email_address, password)
             VALUES ('e1', 's1', 'a@example.com', 'local-secret')",
            [],
        )
        .unwrap();
        let status: String = conn
            .query_row(
                "SELECT sync_status FROM email_accounts WHERE id = 'e1'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(status, "local_only");

        let actor_email: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('activity_log') WHERE name = 'actor_email'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(actor_email, 0);
    }
}
