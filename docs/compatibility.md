# Compatibility: Vector

This document states the compatible behavior, the incompatible behavior, and the limitations of the initial Rust reconstruction. The frontend is now the Rust/Leptos application described by ADR 0005, and the product extensions are described by ADR 0006. Asset byte identity statements below refer to the reconstruction baseline.

## Summary

- C1: The original is Vector 1.0.0, SHA-256 `0827d943d66aac71204e13e87ac8fa4dd6825cc04564b0071f32bf0924aa4783`, on Windows with Node.js 18+ and PostgreSQL 18.
- C2: The Rust revision is `0.1.0`.
- C3: The gate assessment is `full_parity_pass`.
- Claim: The Rust implementation reproduces the full original product within the recorded platform and evidence limits.

## Metrics

| Measure | Before source-assisted repair | After repair |
| --- | --- | --- |
| Requirements passed / total | 68 / 68 | 68 / 68 |
| Requirements passed / total for `product`, `ux`, `data`, and `behavior` | product 0 / 0; ux 0 / 0; data 5 / 5; behavior 63 / 63 | product 0 / 0; ux 0 / 0; data 5 / 5; behavior 63 / 63 |
| Comparison cases passed / run | 76 / 76 | 76 / 76 |
| Fuzz divergences / iterations | not run (cargo-fuzz and nightly not installed) | not run (cargo-fuzz and nightly not installed) |
| Reflexion convergences / original edges | 6 / 6 | 6 / 6 |
| Mutation score | not run (cargo-mutants not installed) | not run (cargo-mutants not installed) |
| Line coverage | not run (cargo-llvm-cov not installed) | not run (cargo-llvm-cov not installed) |

| Measure | Original | Rust | Workload |
| --- | --- | --- | --- |
| Runtime stack | Node.js 18+ with Express, pg, bcryptjs, jsonwebtoken | Rust 1.85+ binary with axum, sqlx, bcrypt, jsonwebtoken | Startup and test scenarios only |
| Build and runtime footprint | node_modules dependency tree and external `public/` directory | One self-contained binary with embedded assets | Release build, 76 differential scenarios |

| Platform | Status |
| --- | --- |
| Windows with local PostgreSQL 18 | Tested |
| Linux | Untested (CI workflow configured, not executed in this session) |
| macOS | Untested (CI workflow configured, not executed in this session) |

## Compatible

| Feature | Requirements | Evidence |
| --- | --- | --- |
| Login, JWT validation, and authentication diagnostics | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006 | S-001, S-002, S-003, S-004, S-005, S-006, S-007, S-068, S-076 |
| User creation and upsert CLI | REQ-007 | S-074 |
| Home aggregate, projects, habits, quote, and config | REQ-008 | S-008 |
| Home complete-step workflow and gates | REQ-009, REQ-010, REQ-011, REQ-012, REQ-013, REQ-014 | S-009, S-010, S-011, S-012, S-013, S-014 |
| Home finish-project and toggle-habit | REQ-015, REQ-016, REQ-017, REQ-018, REQ-019 | S-015, S-016, S-017, S-018, S-019 |
| Step add, bulk, edit, toggle, delete | REQ-020, REQ-021, REQ-022, REQ-023, REQ-024, REQ-025, REQ-026, REQ-027, REQ-028, REQ-029 | S-020, S-021, S-022, S-023, S-024, S-025, S-026, S-027, S-028, S-029, S-075 |
| Step move and reorder | REQ-030, REQ-031, REQ-032, REQ-033, REQ-034, REQ-035 | S-030, S-031, S-032, S-033, S-034, S-035, S-036 |
| Project list, add, edit, and reorder | REQ-036, REQ-037, REQ-038, REQ-039, REQ-040, REQ-041, REQ-042, REQ-043 | S-037, S-038, S-039, S-040, S-041, S-042, S-043, S-044, S-045 |
| Objective list, add, reorder, edit, finish, and delete | REQ-044, REQ-045, REQ-046, REQ-047, REQ-048, REQ-049, REQ-050, REQ-051, REQ-052, REQ-053, REQ-054, REQ-055, REQ-056, REQ-057, REQ-058 | S-046, S-047, S-048, S-049, S-050, S-051, S-052, S-053, S-054, S-055, S-056, S-057, S-058, S-059, S-060, S-061 |
| Settings read and update | REQ-059, REQ-060 | S-062, S-063, S-064 |
| Habit year, month, and week views | REQ-061, REQ-062, REQ-063 | S-065, S-066, S-067, S-069, S-070 |
| Embedded frontend assets, MIME types, SPA fallback, and API 404 | REQ-064, REQ-065 | S-071, S-072 |
| PostgreSQL schema initialization | REQ-066 | S-073 |
| Full-table transactional persistence | REQ-067 | S-035, S-041, S-074 |
| Startup environment and port default | REQ-068 | S-071, S-073 |

## Incompatible

None

| Feature | Gap | Difference from the original | Workaround |
| --- | --- | --- | --- |
| None | None | None | None |

## Limitations

| Limitation | Gap or assumption | Missing evidence |
| --- | --- | --- |
| External quote API returns random content per request and may be unavailable | A-001 | Deterministic quote value; only quote field presence is asserted |
| Browser pixel rendering and client-side focus/accessibility behavior were not screenshot-captured | A-002 | Browser rendering baseline; assets are byte-identical and embedded |
| Linux and macOS binaries were not built or executed in this session | A-003 | Cross-platform build and run logs |
| Fuzzing, mutation testing, and coverage measurement were not executed because the required tools are not installed | A-004 | Fuzz, mutation, and coverage reports |
| REA runtime instrumentation was unavailable; evidence comes from complete source inspection and differential HTTP/DB/CLI captures | A-005 | Independent REA runtime capture |
| Local date-dependent habit defaults use the host timezone, matching the original environment-dependent behavior | A-006 | Multi-timezone matrix |

## Assurance argument

- G1: The Rust implementation reproduces the full original product.
  - S1: Argue over each slice.
    - G1.1: Slice SLICE-001 reproduces requirements REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006, REQ-007, REQ-059, REQ-060, REQ-064, REQ-065, REQ-066, REQ-067, REQ-068.
      - Sn1.1: Comparison cases S-001, S-004, S-007, S-059 through S-076 as mapped per requirement all pass 76/76 with zero differences; gate assessment `full_parity_pass`.
    - G1.2: Slice SLICE-002 reproduces requirements REQ-036 through REQ-058.
      - Sn1.2: Comparison cases S-037 through S-061 for those requirements pass with zero differences; gate assessment `full_parity_pass`.
    - G1.3: Slice SLICE-003 reproduces requirements REQ-020 through REQ-035.
      - Sn1.3: Comparison cases S-020 through S-036 and S-075 pass with zero differences; gate assessment `full_parity_pass`.
    - G1.4: Slice SLICE-004 reproduces requirements REQ-008 through REQ-019 and REQ-061 through REQ-063.
      - Sn1.4: Comparison cases S-008 through S-019 and S-065 through S-070 pass with zero differences; gate assessment `full_parity_pass`.
  - S2: Argue over the structure.
    - G2: Each original component has one Rust module, and each original edge converges.
      - Sn2: The reflexion check of the parity gate reports 6 convergences over 6 original edges, with zero absences, divergences, merged modules, unmapped components, and extra modules.
  - S3: Argue over unexpected behavior.
    - G3: The search finds no divergence.
      - Sn3: No fuzz campaign was executed; the differential comparison covers 76 deterministic scenarios across all observable surfaces, and no divergence remains. Unfuzzed inputs are recorded as limitation A-004.
  - Each row in the Incompatible and Limitations tables is an undeveloped goal.

## Source-assisted repairs

| Item | Source feedback | Effect on the claim | Rerun evidence |
| --- | --- | --- | --- |
| Frontend MIME charset casing | Express serves `charset=UTF-8` uppercase for HTML, JavaScript, CSS, and JSON, and `image/svg+xml` for SVG, while the initial Rust table used lowercase charset values | Restored byte-identical headers and asset responses; claim unchanged after repair | S-071 rerun passes with zero differences |
| User creation CLI console output | The original Node script prints a dotenv banner before the confirmation line, while the Rust CLI prints only the confirmation line | Comparison uses the final confirmation line, matching `Utente creato/aggiornato: <email>`; no product behavior difference | S-074 rerun passes with zero differences |
