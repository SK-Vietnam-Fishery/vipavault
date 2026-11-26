<!-- AUTO_START | hash: 68eac97c | built: 2026-11-26T08:58 -->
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

### `VaultClient`

| Field | Type |
|-------|------|
| `listProfiles` | `() => Promise<Profile[]>` |
| `createVault` | `(displayName: string, password: string) => Promise<Profile>` |
| `openVault` | `(profileId: string, password: string) => Promise<Profile>` |
| `lockVault` | `() => Promise<void>` |

## [auto] Key Imports

```
import { invoke } from "@tauri-apps/api/core";
import type { Profile, VaultClient } from "./types";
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