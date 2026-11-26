<!-- AUTO_START | hash: de948c9d | built: 2026-11-26T09:21 -->
# Context: `src-tauri/src/commands`

> **[auto-generated — không sửa tay phần này]**  
> Language: `rust`  
> Source files: 3

## [auto] Tauri Commands (IPC Bridge)

Các hàm được expose ra frontend qua `invoke()`:

- **`app_status`**
  ```rust
  pub fn app_status() -> AppStatus
  ```
- **`vault_status`**
  ```rust
  pub fn vault_status(state: State<'_, AppState>) -> Result<VaultStatusDto, ApiError>
  ```
- **`list_profiles`**
  ```rust
  pub fn list_profiles(state: State<'_, AppState>) -> Result<Vec<Profile>, ApiError>
  ```
- **`create_vault`**
  ```rust
  pub fn create_vault(state: State<'_, AppState>, display_name: String, password: String) -> Result<Profile, ApiError>
  ```
- **`open_vault`**
  ```rust
  pub fn open_vault(state: State<'_, AppState>, profile_id: String, mut password: String) -> Result<Profile, ApiError>
  ```
- **`dashboard_summary`**
  ```rust
  pub fn dashboard_summary(state: State<'_, AppState>) -> Result<crate::vault::Dashboard, ApiError>
  ```
- **`lock_vault`**
  ```rust
  pub fn lock_vault(state: State<'_, AppState>) -> Result<(), ApiError>
  ```
- **`get_app_settings`**
  ```rust
  pub fn get_app_settings(state: State<'_, AppState>) -> settings::AppSettings
  ```
- **`set_operator_email`**
  ```rust
  pub fn set_operator_email(state: State<'_, AppState>, email: String) -> Result<settings::AppSettings, ApiError>
  ```

## [auto] Public Functions

### `create_vault_in` (line 42)
```rust
pub fn create_vault_in(state: &AppState, display_name: String, mut password: String) -> Result<Profile, ApiError>
```

### `new` (line 39)
```rust
pub fn new(data_dir: impl Into<PathBuf>) -> Self
```

### `status` (line 46)
```rust
pub fn status(&self) -> VaultStatusDto
```

### `create` (line 65)
```rust
pub fn create(&mut self, display_name: String, mut password: String) -> Result<Profile, ApiError>
```

### `open` (line 71)
```rust
pub fn open(&mut self, profile_id: String, mut password: String) -> Result<Profile, ApiError>
```

### `dashboard` (line 77)
```rust
pub fn dashboard(&self, include_admin: bool) -> Result<crate::vault::Dashboard, ApiError>
```

### `lock` (line 88)
```rust
pub fn lock(&mut self) -> Result<(), ApiError>
```

### `new` (line 122)
```rust
pub fn new(data_dir: impl Into<PathBuf>) -> Self
```

### `default_data_dir` (line 131)
```rust
pub fn default_data_dir() -> PathBuf
```

### `load` (line 31)
```rust
pub fn load(path: &Path) -> AppSettings
```

### `ensure_write` (line 83)
```rust
pub fn ensure_write(role: MachineRole) -> Result<(), ApiError>
```

### `ensure_provider_api` (line 92)
```rust
pub fn ensure_provider_api(_role: MachineRole, sync_enabled: bool) -> Result<(), ApiError>
```

### `email_format` (line 102)
```rust
pub fn email_format(value: &str) -> bool
```

## [auto] Structs

### `ApiError`
_derives: Debug, Clone, PartialEq, Eq, Serialize_

| Field | Type |
|-------|------|
| `code` | `&'static str` |

### `VaultStatusDto`
_derives: Debug, Clone, PartialEq, Eq, Serialize, Debug, Clone, PartialEq, Eq, Serialize_

| Field | Type |
|-------|------|
| `unlocked` | `bool` |
| `profile_id` | `Option<String>` |
| `display_name` | `Option<String>` |

### `VaultSession`
_derives: Debug, Clone, PartialEq, Eq, Serialize_

| Field | Type |
|-------|------|
| `store` | `VaultStore` |
| `open` | `Option<crate::vault::OpenVault>` |

### `AppState`
_derives: Debug, Clone, PartialEq, Eq, Serialize_

| Field | Type |
|-------|------|
| `session` | `Mutex<VaultSession>` |
| `settings_path` | `PathBuf` |

### `AppSettings`
_derives: Debug, Clone, Copy, PartialEq, Eq, Serialize, Debug, Clone, PartialEq, Eq, Serialize_

| Field | Type |
|-------|------|
| `machine_role` | `MachineRole` |
| `sync_enabled` | `bool` |
| `operator_email` | `Option<String>` |
| `operator_label` | `String` |

## [auto] Key Imports

```
use tauri::State;
use zeroize::Zeroize;
use crate::vault::Profile;
use crate::{app_info, AppStatus};
pub use session::{default_data_dir, ApiError, AppState, VaultStatusDto};
use super::*;
use std::path::PathBuf;
use std::sync::Mutex;
use serde::Serialize;
use crate::vault::{Profile, VaultError, VaultStore};
// ... +5 more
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