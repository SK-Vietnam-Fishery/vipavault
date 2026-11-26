<!-- AUTO_START | hash: 3614b5dd | built: 2026-11-26T09:06 -->
# Context: `src`

> **[auto-generated — không sửa tay phần này]**  
> Language: `typescript`  
> Source files: 3

## [auto] Public Functions

### `App` (line 7)
```typescript
export function App({ client }: { client: VaultClient })
```

## [auto] Key Imports

```
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "./App";
import type { Profile, VaultClient } from "./api/types";
import { FormEvent, useEffect, useState } from "react";
import React from "react";
import ReactDOM from "react-dom/client";
import { tauriClient } from "./api/tauriClient";
import "./styles.css";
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