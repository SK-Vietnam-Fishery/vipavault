<!-- AUTO_START | hash: c2a8515a | built: 2026-11-26T09:21 -->
# Context: `src-tauri/src/vault`

> **[auto-generated — không sửa tay phần này]**  
> Language: `rust`  
> Source files: 7

## [auto] Public Functions

### `classify_expiry` (line 52)
```rust
pub fn classify_expiry(expires_at: Option<i64>, now: i64) -> AlertLevel
```

### `summary` (line 66)
```rust
pub fn summary(conn: &Connection, now: i64, include_admin: bool) -> Result<Dashboard, VaultError>
```

### `code` (line 24)
```rust
pub fn code(self) -> &'static str
```

### `encode` (line 14)
```rust
pub fn encode(header: &Header) -> [u8; HEADER_LEN]
```

### `decode` (line 25)
```rust
pub fn decode(bytes: &[u8]) -> Result<(Header, &[u8]), VaultError>
```

### `wrap` (line 64)
```rust
pub fn wrap(header: &Header, payload: &[u8]) -> Vec<u8>
```

### `looks_like_plaintext_sqlite` (line 71)
```rust
pub fn looks_like_plaintext_sqlite(payload: &[u8]) -> bool
```

### `production` (line 15) — Spec §3: 64 MiB, 3 iterations. Parallelism is unspecified; 1 keeps the cost on one core.
```rust
pub fn production() -> Self
```

### `fast` (line 24)
```rust
pub fn fast() -> Self
```

### `derive` (line 37)
```rust
pub fn derive(password: &str, salt: &[u8], params: KdfParams) -> Result<Self, VaultError>
```

### `random_salt` (line 61)
```rust
pub fn random_salt() -> Result<[u8; 32], VaultError>
```

### `encode_hex` (line 67)
```rust
pub fn encode_hex(bytes: &[u8]) -> Zeroizing<String>
```

### `apply` (line 8)
```rust
pub fn apply(conn: &Connection) -> Result<(), VaultError>
```

### `new` (line 39)
```rust
pub fn new(data_dir: impl Into<PathBuf>) -> Self
```

### `list_profiles` (line 45)
```rust
pub fn list_profiles(&self) -> Result<Vec<Profile>, VaultError>
```

### `create` (line 49)
```rust
pub fn create(&self, display_name: &str, password: &str) -> Result<OpenVault, VaultError>
```

### `create_with_kdf` (line 54)
```rust
pub fn create_with_kdf(&self, display_name: &str, password: &str, params: KdfParams) -> Result<OpenVault, VaultError>
```

### `open` (line 122)
```rust
pub fn open(&self, profile_id: &str, password: &str) -> Result<OpenVault, VaultError>
```

### `profile` (line 208)
```rust
pub fn profile(&self) -> &Profile
```

### `connection` (line 212)
```rust
pub fn connection(&self) -> Result<&Connection, VaultError>
```

### `save` (line 216)
```rust
pub fn save(&mut self) -> Result<(), VaultError>
```

### `lock` (line 222)
```rust
pub fn lock(mut self) -> Result<(), VaultError>
```

## [auto] Structs

### `ProviderRow`
_derives: Debug, Clone, Copy, PartialEq, Eq, Serialize, Debug, Clone, PartialEq, Serialize_

| Field | Type |
|-------|------|
| `provider` | `String` |
| `service_count` | `i64` |
| `monthly_cost` | `f64` |

### `AttentionRow`
_derives: Debug, Clone, PartialEq, Serialize, Debug, Clone, PartialEq, Serialize_

| Field | Type |
|-------|------|
| `label` | `String` |
| `kind` | `String` |
| `alert` | `AlertLevel` |
| `expires_at` | `i64` |
| `days_remaining` | `i64` |

### `DiskRow`
_derives: Debug, Clone, PartialEq, Serialize, Debug, Clone, PartialEq, Serialize, Debug, Clone, PartialEq, Serialize_

| Field | Type |
|-------|------|
| `label` | `String` |
| `used_mb` | `i64` |
| `quota_mb` | `i64` |

### `Dashboard`
_derives: Debug, Clone, PartialEq, Serialize, Debug, Clone, PartialEq, Serialize, Debug, Clone, PartialEq, Serialize_

| Field | Type |
|-------|------|
| `monthly_cost` | `f64` |
| `active_services` | `i64` |
| `alert_red` | `i64` |
| `alert_yellow` | `i64` |
| `providers` | `Vec<ProviderRow>` |
| `attention` | `Vec<AttentionRow>` |
| `email_count` | `Option<i64>` |
| `disks` | `Option<Vec<DiskRow>>` |

### `Header`
_derives: Clone, Debug, PartialEq, Eq_

| Field | Type |
|-------|------|
| `salt` | `[u8; 32]` |
| `params` | `KdfParams` |

### `KdfParams`
_derives: Clone, Copy, Debug, PartialEq, Eq_

| Field | Type |
|-------|------|
| `memory_kib` | `u32` |
| `iterations` | `u32` |
| `parallelism` | `u32` |

### `DerivedKey`
_derives: Clone, Copy, Debug, PartialEq, Eq, Zeroize_

### `Profile`
_derives: Debug, Clone, Serialize, Deserialize, PartialEq, Eq_

| Field | Type |
|-------|------|
| `id` | `String` |
| `display_name` | `String` |
| `hvault_path` | `String` |
| `created_at` | `i64` |

### `VaultStore`
_derives: Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Debug, Default, Serialize, Deserialize_

| Field | Type |
|-------|------|
| `data_dir` | `PathBuf` |

### `OpenVault`
_derives: Debug, Default, Serialize, Deserialize_

| Field | Type |
|-------|------|
| `conn` | `Option<Connection>` |
| `key` | `DerivedKey` |
| `header` | `Header` |
| `hvault_path` | `PathBuf` |
| `session_path` | `PathBuf` |
| `rofile` | `Profile` |

## [auto] Key Imports

```
use rusqlite::Connection;
use serde::Serialize;
use super::error::VaultError;
use super::*;
use thiserror::Error;
use super::kdf::KdfParams;
use argon2::{Algorithm, Argon2, Params, Version};
use zeroize::{Zeroize, Zeroizing};
pub use dashboard::{summary, Dashboard};
pub use error::VaultError;
// ... +10 more
```

<!-- AUTO_END -->

<!-- MANUAL_START -->
## [manual] Design Decisions
> Tại sao module này được thiết kế như vậy? Trade-off gì đã được chọn?

_Chưa có ghi chú._

## [manual] Invariants & Constraints
> Các quy tắc KHÔNG BAO GIỜ được vi phạm khi sửa code ở đây.

_Chưa có ghi chú._

## [manual] Test Strategy
> Cách test module này: unit/integration, mock gì, test case quan trọng nhất là gì?

_Chưa có ghi chú._

## [manual] Behavior chưa implement (TODO)
> Các behavior đã thiết kế nhưng chưa code. LLM đọc để không "sáng tác" sai hướng.

_Chưa có ghi chú._
<!-- MANUAL_END -->