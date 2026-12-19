# OBS-02 / ECO-00C: low-contrast temperature contours
Status: isolated candidate, not released. It addresses a display problem, not the rate at which cells exchange heat.

A paused, empty v264 world starts at 20 °C. A 59-cell-diameter native heat-brush spot with a +3 °C centre dose gives real native values from 20 through 23 °C. The existing temperature layer reports those correct extrema but draws **zero contour segments** because the next multiple of its minimum interval is 25 °C. A tinted fill still exists; this does not demonstrate that diffusion stopped.

The product change only selects a 1 °C interval for a nonuniform temperature field whose global range is below 5 °C. It uses existing marching squares on the original integer field; it does not change thermal propagation, masks, colours, fill or thresholds for larger scenes. A uniform field keeps its existing display and no contour. A cold/ice/lava outlier can still set the global range and leave local contrasts invisible: this is not a solution for local autoscaling.

## Evidence
- Archived public source f37829912585c0b737ce0f62fd0c9e63bdd4b584, dist ed38f6b8999ea39a64497506be145d1908e4fc86. Exact published v264 baseline test SHA 2cc26fe1091ec3163b2b89ec69aef4c51488f593, [Actions 50488183905](https://github.com/SeptYagu/sandspiel/actions/runs/50488183905), [baseline evidence 17309488927](https://github.com/SeptYagu/sandspiel/actions/runs/50488183905/artifacts/17309488927).
- Product-only commit 96d799accd27efab1b1088c9ac7c9a87ed97d71a; test and isolated cloud build f50365e02243ff7ea0b85bec4a21dd6f93f1a5af, [comparison workflow](https://github.com/SeptYagu/sandspiel/actions/runs/50488369445).
- Paused simulated 300/450 worlds run in real Chromium/WASM (EN desktop, ZH portrait and EN landscape viewports). The probe opens the ordinary in-game temperature button, checks the visible localized legend, recorded numeric labels, native centre/background, grid counts and segment count. Digest of *all* temperatures and species, simulation tick and undo/redo depths are unchanged by the view. Empty-map soil moisture remains inapplicable, not zero. Existing overlay redraw/throttling and saddle geometry tests run separately.
- No concurrent observer access, hardware performance trial, actual phone, new public source marker, or live hardware release is claimed. Read-back of arbitrary old user saves and wall-clock simulation speed are outside this display-only test.

## Actual results
[Comparison artifact 17310505408](https://github.com/SeptYagu/sandspiel/actions/runs/50488369445/artifacts/17310505408), SHA256 6f3c8c4708bada70faa35a25f9a4203f44c037d3087e0c12c41462e0cc6ccdc3. All three profiles produced identical segment counts.

| Measured field | v264 | Isolated fix |
|---|---|---|
| 20–20 °C | zero, no labels | zero, no labels |
| 20–23 °C | interval 5, **zero** | interval 1, **612 segments**, visible label 21 |
| 20–60 °C | interval 5, 1480 segments, label 25 | unchanged |

The 612 count denotes marching-square **segments**, not 612 separate isotherms. Both versions were checked with the same fixture and exact source markers. This is not a physical-device or public release sign-off.
