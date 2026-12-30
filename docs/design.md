# Vector: faithful Rust design

This design implements the full product for target SHA-256 `0827d943d66aac71204e13e87ac8fa4dd6825cc04564b0071f32bf0924aa4783`.
It follows arc42 sections. The ledger `.rustify/recovered/model.yaml` holds the records.

## Solution strategy

The original execution model is a single-threaded Node.js 18+ Express process with async request handlers, a shared `pg` connection pool, one synchronous bcryptjs check per login, and one outbound HTTPS quote fetch per home request.
The Rust execution model is a multi-threaded Tokio runtime inside one `vector` binary using axum 0.8 for HTTP, sqlx 0.8 for PostgreSQL, blocking bcrypt verification on a blocking thread, and reqwest 0.12 for the quote fetch.
The design preserves per-request route dispatch order (login exemption, auth middleware, JSON body parsing, handler validation before lookup), request-independent database transaction boundaries, exact Italian diagnostics and HTTP status codes, Express-compatible MIME types and unknown `/api/*` HTML 404 output, and byte-identical embedded frontend assets.

## Building blocks

| Crate | Kind | Original container | Public contract |
| --- | --- | --- | --- |
| `vector` | bin and lib | C-001 | `vector::server::run`, `vector::db`, `vector::auth`, `vector::domain`, `vector::quote`, `vector::frontend` |
| `vector-web` | bin (WASM) | C-007 | Leptos 0.8 CSR frontend compiled by Trunk into `crates/vector/public` |

| Original component | Rust module | Responsibility and boundary | Preserved state and interfaces |
| --- | --- | --- | --- |
| C-001 | `crates/vector/src/server.rs` | Express-compatible HTTP route table, auth middleware, JSON validation, status codes, SPA and `/api/*` fallbacks, and startup wiring in `main.rs` | All `/api/*` routes and diagnostics from REQ-001 through REQ-065; router state holds the sqlx pool and JWT secret |
| C-002 | `crates/vector/src/db.rs` | Schema initialization, full-table transactional reads and writes for config, logs, steps, objectives, and users | PostgreSQL tables `projects`, `objectives`, `steps`, `habits`, `log_entries`, `app_config`, `users` from REQ-066 and REQ-067 |
| C-003 | `crates/vector/src/auth.rs` | bcrypt password verification and hashing, HS256 JWT signing and verification, bearer claim extraction | JWT claims `sub`, `email`, `iat`, `exp` with 30-day expiry and bcrypt cost 12 from REQ-001, REQ-005, REQ-007 |
| C-004 | `crates/vector/src/domain.rs` | Domain models, ordering and active-objective rules, home action flags, priority and daily-limit gates, habit levels and streaks, bulk step parsing, clamping, identifier generation | JSON model shapes and rules from REQ-008 through REQ-063 |
| C-005 | `crates/vector/src/quote.rs` | Outbound random quote fetch with null fallback | Home `quote` field contract from REQ-008 |
| C-006 | `crates/vector/src/frontend.rs` | `include_dir!` embedding of the built frontend bundle in `crates/vector/public`, MIME resolution, and SPA fallback | Hashed assets, `application/wasm`, and SPA fallback from REQ-064 (ADR 0005) |
| C-007 | `crates/vector/web` | Rust/Leptos CSR application (login, home, projects, archived, habits, settings, modals, toasts, theme) built with Trunk | Web UI over the JSON API; source in `crates/vector/web`, output in `crates/vector/public` |
| C-008 | `crates/vector/src/{domain,server,db}.rs` | Value-based project ranking, system habits, custom habit CRUD, and gamification (ADR 0006) | Extended project fields, home `gamification`, habits views, and Italian diagnostics |

The storage module depends on the domain module (`EDGE-006`) for row-to-model types, and the HTTP service depends on auth, storage, domain, frontend, and quote (`EDGE-001` through `EDGE-005`).
No other cross-module references exist in the Rust source; the reflexion check records zero absences and zero divergences.

## Runtime

| Slice | Kind and risk | Requirements | Scenario that proves the slice |
| --- | --- | --- | --- |
| SLICE-001 | skeleton, high | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006, REQ-007, REQ-059, REQ-060, REQ-064, REQ-065, REQ-066, REQ-067, REQ-068 | S-001, S-004, S-007, S-071, S-072, S-073, S-074 |
| SLICE-002 | slice, medium | REQ-036, REQ-037, REQ-038, REQ-039, REQ-040, REQ-041, REQ-042, REQ-043, REQ-044, REQ-045, REQ-046, REQ-047, REQ-048, REQ-049, REQ-050, REQ-051, REQ-052, REQ-053, REQ-054, REQ-055, REQ-056, REQ-057, REQ-058 | S-037, S-038, S-043, S-046, S-048, S-053, S-056, S-061 |
| SLICE-003 | slice, medium | REQ-020, REQ-021, REQ-022, REQ-023, REQ-024, REQ-025, REQ-026, REQ-027, REQ-028, REQ-029, REQ-030, REQ-031, REQ-032, REQ-033, REQ-034, REQ-035 | S-020, S-024, S-025, S-029, S-031, S-035 |
| SLICE-004 | slice, high | REQ-008, REQ-009, REQ-010, REQ-011, REQ-012, REQ-013, REQ-014, REQ-015, REQ-016, REQ-017, REQ-018, REQ-019, REQ-061, REQ-062, REQ-063 | S-008, S-009, S-012, S-015, S-018, S-065, S-067, S-070 |

## Cross-cutting concepts

The error model is typed internal errors mapped at the HTTP boundary to the original diagnostics: HTTP 400/401/404 with `{"ok":false,"error":"<exact Italian message>"}` for documented rejections, HTTP 400 `{"ok":false}` for step edit, reset, and step reorder validation, and HTTP 200 `{"ok":true}` without entity fields for unknown step edit and toggle.
The I/O boundaries are a single sqlx PostgreSQL pool initialized from `DATABASE_URL`, the system clock for UTC `today` and ISO 8601 timestamps plus local timezone for habit defaults, one reqwest HTTPS client for the motivational quote API, environment variables and `.env` loaded with environment precedence, and embedded static files via `include_dir!`.
The data formats are PostgreSQL rows mapped to camelCase JSON models with null optional fields omitted, `date` read as `YYYY-MM-DD` strings, `log_entries` as JSONB maps, ISO 8601 millisecond UTC timestamps, and original frontend assets with original MIME types.

## Decisions

| ADR | Decision | Status |
| --- | --- | --- |
| [0001](adr/0001-rust-runtime-stack.md) | Use axum on Tokio with sqlx, bcrypt, jsonwebtoken, reqwest, and include_dir | accepted |
| [0002](adr/0002-embed-original-frontend-assets.md) | Embed the original compiled frontend assets with `include_dir!` and reproduce Express MIME types | superseded by 0005 |
| [0003](adr/0003-preserve-route-order-and-diagnostics.md) | Reproduce route dispatch order, middleware gate, validation order, and exact diagnostics manually | accepted |
| [0004](adr/0004-full-table-transactional-writes.md) | Keep full-table transactional persistence and explicit schema initialization | accepted |
| [0005](adr/0005-leptos-wasm-frontend.md) | Replace the React bundle with a Rust/Leptos WASM frontend built by Trunk and embedded with `include_dir!` | accepted |
| [0006](adr/0006-value-engine-and-gamification.md) | Rank projects by declared dollar value with urgency/effort tie-breakers, add system habits and gamification | accepted |

## Risks and gaps

The open gaps are none.
The blocked slices are none.
