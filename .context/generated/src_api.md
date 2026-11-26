<!-- AUTO_START | hash: 5f03c1e6 | built: 2026-11-26T09:21 -->
# Context: `src/api`

> **[auto-generated — không sửa tay phần này]**  
> Language: `typescript`  
> Source files: 2

## [auto] Public Functions

### `tauriClient` (line 5)
```typescript
export function tauriClient()
```

## [auto] Types & Interfaces

### `Profile`

| Field | Type |
|-------|------|
| `id` | `string` |
| `display_name` | `string` |

### `MachineRole`

### `AppSettings`

| Field | Type |
|-------|------|
| `machine_role` | `MachineRole` |
| `sync_enabled` | `boolean` |
| `operator_email` | `string | null` |
| `operator_label` | `string` |

### `AlertLevel`

### `AttentionRow`

| Field | Type |
|-------|------|
| `label` | `string` |
| `kind` | `string` |
| `alert` | `AlertLevel` |
| `expires_at` | `number` |
| `days_remaining` | `number` |

### `ProviderRow`

| Field | Type |
|-------|------|
| `rovider` | `string` |
| `service_count` | `number` |
| `monthly_cost` | `number` |

### `DiskRow`

| Field | Type |
|-------|------|
| `label` | `string` |
| `sed_mb` | `number` |
| `quota_mb` | `number` |

### `Dashboard`

| Field | Type |
|-------|------|
| `monthly_cost` | `number` |
| `active_services` | `number` |
| `alert_red` | `number` |
| `alert_yellow` | `number` |
| `roviders` | `ProviderRow[]` |
| `attention` | `AttentionRow[]` |
| `email_count` | `number | null` |
| `disks` | `DiskRow[] | null` |

### `VaultClient`

| Field | Type |
|-------|------|
| `listProfiles` | `() => Promise<Profile[]>` |
| `createVault` | `(displayName: string, password: string) => Promise<Profile>` |
| `openVault` | `(profileId: string, password: string) => Promise<Profile>` |
| `lockVault` | `() => Promise<void>` |
| `getAppSettings` | `() => Promise<AppSettings>` |
| `setOperatorEmail` | `(email: string) => Promise<AppSettings>` |
| `dashboardSummary` | `() => Promise<Dashboard>` |

## [auto] Key Imports

```
import { invoke } from "@tauri-apps/api/core";
import type { AppSettings, Dashboard, Profile, VaultClient } from "./types";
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