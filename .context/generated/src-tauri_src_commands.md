<!-- AUTO_START | hash: 5f5357a7 | built: 2026-11-26T09:06 -->
# Context: `src-tauri/src/commands`

> **[auto-generated — không sửa tay phần này]**  
> Language: `rust`  
> Source files: 2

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
  pub fn create_vault(state: State<'_, AppState>, display_name: String, mut password: String) -> Result<Profile, ApiError>
  ```
- **`open_vault`**
  ```rust
  pub fn open_vault(state: State<'_, AppState>, profile_id: String, mut password: String) -> Result<Profile, ApiError>
  ```
- **`lock_vault`**
  ```rust
  pub fn lock_vault(state: State<'_, AppState>) -> Result<(), ApiError>
  ```

## [auto] Public Functions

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

### `lock` (line 77)
```rust
pub fn lock(&mut self) -> Result<(), ApiError>
```

### `new` (line 110)
```rust
pub fn new(data_dir: impl Into<PathBuf>) -> Self
```

### `default_data_dir` (line 117)
```rust
pub fn default_data_dir() -> PathBuf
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
// ... +2 more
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