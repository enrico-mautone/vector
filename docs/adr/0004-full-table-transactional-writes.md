# 0004. Keep full-table transactional persistence and explicit schema initialization

- Status: accepted
- Date: 2026-12-28
- Items: C-002, C-004, REQ-034, REQ-066, REQ-067

## Context

The original storage module in `src/db.js` initializes seven PostgreSQL tables with idempotent DDL and an `ALTER TABLE` backfill for `steps.position`, then rewrites configuration, logs, steps, objectives, and users with full-table operations inside transactions (`writeConfig`, `writeLog`, `writeSteps`, `writeObjectives`, `writeUser`).
Evidence E-003, E-004, E-005, and E-009 records the exact table columns, read order `position ASC NULLS LAST, created_at ASC`, delete-then-upsert behavior, and UUID/bcrypt user upsert semantics.

## Decision

Keep the same schema initialization sequence and the same full-table transactional read and write functions in `crates/vector/src/db.rs`, with row mapping through domain types in `crates/vector/src/domain.rs`.

## Options

| Option | Preserves the original? | Evidence or test |
| --- | --- | --- |
| Preserve schema and full-table transactional reads and writes | Yes, schema, ordering, and upsert semantics match | S-035, S-041, S-073, S-074, E-009 |
| Redesign with normalized per-entity updates and migrations | No, risks different ordering, identifier preservation, and schema shape | Rejected; unobservable performance benefit |
| Store JSON documents instead of tables | No, breaks schema parity and database inspection | Rejected |

## Consequences

The Rust storage layer preserves schema shape, row identifiers, position ordering, and transaction boundaries from the original.
Full-table writes have the same cost profile as the original; optimizing them is out of scope for 1:1 parity and would require new evidence.
