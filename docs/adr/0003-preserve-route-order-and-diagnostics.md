# 0003. Preserve route dispatch order, validation order, and exact diagnostics

- Status: accepted
- Date: 2026-12-28
- Items: C-001, C-003, C-004, REQ-002 through REQ-065

## Context

The original Express application relies on middleware and handler order for observable behavior.
Evidence E-001 through E-008 shows: login is exempt from the bearer gate; every other `/api/*` path, including unknown paths, passes the auth middleware before the Express 404 HTML; project edit looks up the project before validating the blank name; objective edit validates the blank goal before lookup; step edit, step reset, and step reorder return `{"ok":false}` without an `error` key; unknown step edit and toggle return `{"ok":true}` without a `step` key; and gate diagnostics are exact Italian strings.

## Decision

Implement explicit axum route handlers and middleware that reproduce the original dispatch order and validation order, return exact status codes and JSON shapes, and implement the `/api/*` fallback inside the authenticated path set rather than relying on framework defaults.

## Options

| Option | Preserves the original? | Evidence or test |
| --- | --- | --- |
| Manual handlers and middleware preserving original order and messages | Yes, verified scenario by scenario | S-001 through S-076, E-001 through E-008 |
| Framework-default extractors and error responses | No, axum rejections differ from Express JSON/HTML bodies and validation order | Rejected; would diverge on malformed bodies and unknown paths |
| Shared generic validation layer | Partly, but the original validation order differs per route | Rejected; route-specific order is simpler to prove |

## Consequences

Every observed status, diagnostic, and partial-result shape is preserved exactly, including quirks such as HTTP 200 for unknown step edit and toggle and the omitted `error` key on validation-only rejections.
Code duplication of small validation snippets is accepted in exchange for explicit, testable parity.
