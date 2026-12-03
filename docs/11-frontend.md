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

`/health` is an HTTP endpoint, not a page (docs/10).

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
- **Scene (T001-09, rebuilt to `12` §7 in T001-16):** a table that fades into the backdrop; robot arm
  `s1` (blue, round badge) on the left holding the crate (orange, straps in the owner's colour); arm
  `s2` (green, square badge) on the right. The move takes 3 s in beats: `s2` reaches, the crate crouches
  and arcs over the gap, lands with a squash on `s2`, its straps turn green and it glows once, then `s1`
  springs back and turns grey.
- **Words:** a "Play" button; the code line `let s2 = s1;`; labels `s1` and `s2` under the arms. The
  labels and code are HTML around the canvas, not 3D text, to keep the WASM small and the words
  readable by screen readers (T001-12).
- **Keyboard:** with the canvas focused, Space plays the move and Space again resets it; the Play
  button does the same (NFR-003).
- **Behaviour:** a crate held by arm `s1` moves to arm `s2` and `s1` turns into a grey ghost
  (`let s2 = s1;`: `s1` still exists but can no longer be used), AC-001-5. After hydration the page picks WebGPU if the browser gives an adapter, otherwise
  WebGL2, loads `/scenes/<renderer>/scenes.js` and starts it in `<canvas id="scene">` (T001-12).
- **States:** loading: "Loading the 3D scene…", Play disabled; ready: "Scene ready (webgpu)" or
  "(webgl2)", Play enabled; failed: "The 3D scene could not load. The text below explains the
  move.", the words stay. The status line is `aria-live="polite"`.
- **Not in the spike:** reduced motion and captions (NFR-003), filled in §6 before spec 003. The
  scene binds to the canvas once per page load, so it is reached by a full page load, not a
  client-side link.

## 5. Realtime and caching
Filled before spec 003.

## 6. Accessibility
Filled before spec 003 (NFR-003: captions, text walk-through, keyboard, reduced motion).
