# 11 — Frontend

> **Status:** only the spec 001 pages are described. Information architecture, the lesson screens,
> caching and accessibility are filled by `/crew-design` before spec 003 (lesson player).

## 1. Information architecture
Filled before spec 003.

## 2. Routes
| Path | Purpose | Data | Who can see it |
|---|---|---|---|
| `/` | Hello page that proves server rendering and hydration (spec 001, AC-001-1); replaced by the chapter map in spec 003 | none | everyone |
| `/spike/ownership` | Bevy spike for ADR-003 (spec 001, AC-001-5); removed or moved by spec 003 | scene WASM | everyone |

`/healthz` is an HTTP endpoint, not a page (docs/10).

## 3. Screen flow
The two spec 001 pages are not linked to each other. The real flow is drawn before spec 003.
```mermaid
flowchart LR
  home["/"]
  spike["/spike/ownership"]
```

## 4. Screens
### Hello page `/`
- **Words:** heading "rustacean-3d"; one button whose label shows the count, starting at
  "Clicked 0 times".
- **Behaviour:** each press adds one to the count. The page is rendered on the server and the
  button works after hydration.
- **States:** none; the page has no data to load.
- **Responsive:** browser defaults; no design system yet (docs/12).

### Ownership spike `/spike/ownership`
- **Scene (built natively in T001-09):** floor; arm `s1` (blue) on the left holding the crate (orange);
  arm `s2` (green) on the right. The move takes 1.5 s and the crate arcs over the gap.
- **Words:** a "Play" button; the code line `let s2 = s1;`; labels `s1` and `s2` under the arms. The
  labels and code are HTML around the canvas, not 3D text, to keep the WASM small and the words
  readable by screen readers (T001-12).
- **Keyboard:** Space plays the move, Space again resets it (NFR-003).
- **Behaviour:** a crate held by arm `s1` moves to arm `s2` and `s1` fades out (`let s2 = s1;`),
  AC-001-5.
- **States:** loading (scene WASM downloading); no WebGPU (falls back to WebGL2, spec edge cases).

## 5. Realtime and caching
Filled before spec 003.

## 6. Accessibility
Filled before spec 003 (NFR-003: captions, text walk-through, keyboard, reduced motion).
