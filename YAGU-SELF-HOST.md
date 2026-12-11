# Yagu self-hosted Sandspiel

This branch records the Chinese interface and refresh recovery already used on the
Yagu standalone site. The original fork and deployed site are independent; a
branch push does not deploy or change any existing worlds.

- UI translations are in js/local-zh.js. Material IDs, hotkeys, links and drawing
  mechanics are not translated or otherwise remapped.
- js/local-canvas-draft.js saves one working canvas per browser tab. Drawing
  triggers a checkpoint, with a periodic checkpoint while running and an extra
  write when leaving the page. Refresh restores the world paused. Nothing in
  this feature sends a canvas to a server, and shared-world URLs are excluded.
- The draft keeps the existing key yagu-sand-canvas-v1 and format
  {cols, rows, cells}, where cells is base64 of the four raw bytes per cell.
  Stored drafts from the current Yagu site therefore remain readable on the same
  origin. Fluid and undo history are not persisted.
- The fork does not register a cache-first service worker. The root worker
  replaces/unregisters the legacy caching worker, without touching drafts.
- Production should serve dist as static files (with JavaScript and WASM MIME
  types, HTTPS, and the same origin). The Yagu standalone site does not proxy or
  enable the upstream online gallery backend.

## Build and test

1. Install a supported Node version, pnpm 10, Rust, and wasm-pack. Set up the
   wasm32-unknown-unknown target.
2. Run pnpm install --frozen-lockfile.
3. Run node --test test/local-canvas-draft.test.cjs, then pnpm build.
4. For a browser check, draw a scene, wait for the saved indicator, then refresh
   **in the same tab**. Check the restored indicator and paused canvas.

Multi-world saves are deliberately separate from the current one-tab draft; a
future change can continue to use the same cell encoding with named slots.
