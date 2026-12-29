# 0002. Embed the original compiled frontend assets and reproduce Express MIME types

- Status: superseded by ADR 0005
- Date: 2026-12-28
- Items: C-006, REQ-064, REQ-065

## Context

The original service serves the prebuilt React application from `public/` through `express.static` and falls back to `public/index.html` with `res.sendFile` for non-API routes.
Evidence E-008 records the original asset bytes and MIME types: `text/html; charset=UTF-8`, `application/javascript; charset=UTF-8`, `text/css; charset=UTF-8`, `image/svg+xml`, and WOFF2 fonts, plus the Express default HTML 404 for unknown `/api/*` paths after auth middleware.
The original frontend source under `frontend/` is compiled ahead of time; the running service only serves the built directory.

## Decision

Copy the original compiled `public/` directory into `crates/vector/public/` and embed it with `include_dir!`, serving exact bytes with an explicit MIME table matching Express, falling back to `index.html` for non-`/api/` GET routes, and returning an Express-style HTML 404 for unknown `/api/*` paths after the auth gate.

## Options

| Option | Preserves the original? | Evidence or test |
| --- | --- | --- |
| Embed original `public/` bytes and match Express MIME types | Yes, byte identity and headers | S-071, S-072, E-008; frontend unit tests |
| Rewrite the React frontend in Rust/WASM | No, changes bundle bytes, routes, and runtime behavior | Not acceptable for 1:1 parity |
| Read `public/` at runtime from disk | Partly, but deployment would depend on an external directory and unverified file state | Rejected; embedding guarantees the observed bytes |

## Consequences

Frontend delivery is self-contained in the binary and byte-identical to the original capture.
Future edits to the original frontend source would require rebuilding the original bundle and re-embedding it; no gap exists for the target version 1.0.0.
