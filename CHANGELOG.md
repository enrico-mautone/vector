# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning 2.0.0](https://semver.org/).

## [Unreleased]

### Added

- Rust/Leptos CSR web interface in `crates/vector/web`, built with Trunk and embedded into the `vector` binary from `crates/vector/public`.
- Value-based project ranking with optional effective dollar value, WSJF-lite `economico`/`opportunità`/`urgenza`/`sforzo` pickers, `$`–`$$$$$` value rate badge, live rank preview in the project modal, and active/unlocked value totals.
- Archive button beside edit in `/projects` project headers with confirmation dialog, plus read-only `Archiviati` page in the sidebar under `Abitudini`.
- Read-only system habits ("Avanza sui progetti", "Definisci obiettivi") derived from project activity, plus custom habit creation, editing, deletion, and consistency heatmaps (year, month, week).
- Gamification data on home: XP, level and title, level progress, daily XP goal, activity streak, and value unlocked.
- Settings page with priority gates, appearance themes, account actions, and value engine explanation.

### Changed

- Replaced the embedded React bundle with the compiled Leptos/WASM frontend.
- Added the `value_dollars`, `value_economic`, `value_opportunity`, `value_urgency`, and `value_effort` project fields with schema backfill.
- Rename declared value to "Valore Effettivo", allow an empty effective value, and archive projects directly from the header without requiring completed steps.
- Recompute project priority on add, edit, finish, and reorder.
- Serve `.wasm` files as `application/wasm`.

### Fixed

- Fixed project objective buttons that rendered malformed attributes when a `view!` attribute expression contained an unbraced `>`; the stray handler bodies ran on render and caused a `/projects` request and toast loop.
- Serialized PostgreSQL write transactions with a transaction advisory lock to prevent deadlocks under concurrent requests.

## [0.1.0] - 2026-12-28

### Added

- Rust reconstruction of the Vector 1.0.0 HTTP API, authentication, PostgreSQL storage, domain rules, quote client, and embedded React frontend.
- `vector` server binary and `vector create-user <email> <password>` helper.
- Unit and differential validation for the observed API, storage, static asset, and CLI behavior.

[Unreleased]: https://example.invalid/vector/compare/v0.1.0...HEAD
[0.1.0]: https://example.invalid/vector/releases/tag/v0.1.0
