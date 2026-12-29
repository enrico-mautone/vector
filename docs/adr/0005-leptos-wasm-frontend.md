# 0005. Replace the React bundle with a Rust/Leptos WASM frontend

- Status: accepted
- Date: 2026-12-29
- Supersedes: ADR 0002 (asset bytes are no longer byte-identical to the original React bundle)
- Items: C-006, C-007, REQ-064, REQ-065

## Context

The reconstruction initially embedded the compiled React assets from the original `public/` directory to preserve the 1.0.0 parity contract. The product now needs its own premium, responsive interface, new value-based project fields, system habits, gamification, and settings. Maintaining the old React source alongside a Rust backend would keep a second toolchain and a separate frontend language in the repository.

ADR 0002 rejected rewriting the frontend because it would change asset bytes and runtime behavior. That parity constraint applied to the reconstruction phase; it no longer applies to the official Rust version.

## Decision

Build the web interface as a Rust-compiled Leptos 0.8 CSR application in the standalone package `crates/vector/web`, built with Trunk into `crates/vector/public`, and embedded into the server binary with `include_dir!`.

The existing static serving contract remains: `crates/vector/src/frontend.rs` serves the built files from memory, falls back to `index.html` for non-API paths, returns the Express-style HTML 404 for unknown `/api/*` paths, and adds `application/wasm` for `.wasm` files.

The frontend uses the existing CSS design system in `crates/vector/web/styles.css`, including the premium light/dark tokens, app shell, modals, heatmap, and settings layouts.

## Options

| Option | Outcome | Decision |
| --- | --- | --- |
| Keep the original React bundle | Preserves byte parity but cannot show the new Rust features and keeps the old toolchain | Rejected |
| Leptos 0.8 CSR compiled to WASM and embedded in the binary | Single-language Rust repository, one self-contained binary, full feature coverage | Accepted |
| Serve a separate static frontend at runtime | Adds deployment files outside the binary and breaks self-contained delivery | Rejected |

## Consequences

- The repository no longer needs Node.js or npm to build or run Vector.
- `crates/vector/public` is generated output committed as the embedded product asset. Rebuild it with `trunk build` from `crates/vector/web` whenever frontend source changes.
- Asset bytes and MIME types differ from the original React bundle; ADR 0002 remains historical for the reconstruction phase.
- The frontend crate is excluded from the root workspace because it targets `wasm32-unknown-unknown` and has its own Trunk build configuration.
