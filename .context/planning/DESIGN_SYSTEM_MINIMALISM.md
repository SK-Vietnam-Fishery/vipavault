# Minimalism — VipaVault UI

> Written before product UI (0.1.1-S3 and later). No separate design-system package exists in VipaVault or skvn-marine. This note is the rule for screens in 0.1.1–0.4.0.
> Information order follows `docs/design/uiwireframes.md` (login rows, shell, overview). Visual language stays quiet.

## Principles

- One job per screen. Unlock does not browse credentials. The overview does not sync.
- Type and spacing carry hierarchy. No gradients, no illustration, no chart library, no icon font.
- Color is a status signal, and the same status is also a word (Đỏ / Vàng / Xanh, or “Chỉ đọc”).
- Write actions are absent for a viewer, not shown as disabled decoys.
- Copy is short Vietnamese, matching the wireframes.

## Tokens

Use these CSS variables. Do not invent a second palette in a component.

| Token | Value | Use |
|---|---|---|
| `--bg` | `#f4f6f8` | Page |
| `--surface` | `#ffffff` | Card |
| `--ink` | `#1c2430` | Primary text |
| `--muted` | `#5c6b7a` | Labels, hints |
| `--line` | `#e2e6eb` | 1px borders |
| `--accent` | `#1f3a5f` | One primary button, focus ring |
| `--danger` | `#8c2f2f` | Expiry under 7 days, form error |
| `--warn` | `#8a5a12` | Expiry 7–30 days |
| `--ok` | `#1e6b45` | Expiry beyond 30 days |
| `--radius` | `8px` | Cards and inputs. Same cap as the calm UI already in `src/styles.css`. |
| `--space` | `8px` | Padding and gaps are multiples of this |
| `--font` | `Segoe UI, system-ui, sans-serif` | No webfont download |

## Components in scope through 0.4.0

- Card: white surface, 1px line, radius 8px, padding 24px.
- Input: full width, 1px line, no floating label.
- Primary button: accent fill, light text, one per card.
- Secondary button: text on the surface, used for Khoá and Đổi.
- Stat: label in muted, value in ink. No sparkline.
- List row: name, kind, days remaining, text alert. No zebra striping.

## Out of scope

Sync button, email editor, service editor, logos as decoration, toasts, motion except native focus.
