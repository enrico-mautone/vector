# 0001. Use axum on Tokio with sqlx and the standard Rust auth and HTTP clients

- Status: accepted
- Date: 2026-12-28
- Items: C-001, C-002, C-003, C-005, REQ-001, REQ-005, REQ-007, REQ-066

## Context

The original service is a Node.js Express application using `pg`, bcryptjs, jsonwebtoken, dotenv, and native `fetch`.
Evidence E-001, E-002, and E-009 fixes the HTTP contract, JWT algorithm HS256 with a 30-day expiry, bcrypt verification of `$2b$` hashes, bcrypt cost 12 for new hashes, PostgreSQL schema, and environment handling.
The Rust implementation must preserve these observable behaviors without forwarding requests to the original service.

## Decision

Implement the service as one Rust binary and library using axum 0.8 on Tokio 1, sqlx 0.8 with the PostgreSQL runtime-tokio TLS-rustls driver, the `bcrypt` crate for hashing and verification, `jsonwebtoken` 9 for HS256 tokens, `reqwest` 0.12 with rustls for the quote client, `chrono` for dates, and `dotenvy` with environment precedence for configuration.

## Options

| Option | Preserves the original? | Evidence or test |
| --- | --- | --- |
| axum + tokio + sqlx + bcrypt + jsonwebtoken + reqwest | Yes, same HTTP, JWT, bcrypt, and PostgreSQL observable contract | S-001 through S-076; `cargo test --locked` unit tests |
| actix-web + deadpool-postgres + ring JWT | Yes in principle, but different dependency and middleware model with no parity benefit | Not chosen; no evidence value |
| Keep Node.js and wrap it | No, violates the reconstruction goal and forwards to the original | Not acceptable |

## Consequences

The Rust binary preserves the HTTP, auth, persistence, and quote behaviors with an async multi-threaded runtime and a blocking-thread bcrypt path.
The original Node event-loop scheduling order beyond request ordering is not preserved, and no product gap results because responses are independent per request.
The original `pg` connection pool sizing is replaced by a sqlx pool with bounded connections; no observed contract depends on pool internals.
