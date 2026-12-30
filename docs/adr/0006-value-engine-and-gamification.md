# 0006. Value-based project ranking, system habits, and gamification

- Status: accepted
- Date: 2026-12-29
- Items: C-002, C-004, C-008

## Context

The original reconstruction focused on parity with the 1.0.0 API. The product direction requires projects to declare their value in dollars, with higher-value projects done first, and adds two system habits and gamification feedback to reinforce daily progress.

## Decision

Projects store optional numeric fields `value_dollars`, `value_economic`, `value_opportunity`, `value_urgency`, and `value_effort`. `valueDollars` is the optional "Valore Effettivo" and may be null/empty; invalid non-empty values return HTTP 400 with `Valore del progetto mancante.`. Edits may change any value field. Schema initialization adds the columns and backfills existing rows.

The frontend computes the project value rate from the four 1-5 parameters using the legacy WSJF-lite formula `(economico + opportunità + urgenza) / sforzo`, mapped to `$`–`$$$$$` with `clamp(round(score), 1, 5)`.

Active projects are ranked by:

1. `valueDollars` descending (missing counts as zero).
2. `valueUrgency` descending.
3. `valueEffort` ascending.
4. Manual priority ascending.

Priority is recomputed after add, edit, finish, and reorder. A project is workable only when its priority rank is at most 5; the daily task limit by rank is 5, 4, 3, 2, 1 for ranks 1 to 5. Archiving is available from the `/projects` header or home and moves the project to the read-only `/archived` page under `Abitudini`.

Two read-only system habits are derived rather than stored as editable rows:

- `__work_on_projects__` ("Avanza sui progetti") reflects steps completed or project work done.
- `__set_goals__` ("Definisci obiettivi") reflects objectives created.

Custom habits remain editable through habit CRUD endpoints. Attempts to edit or delete a system habit return HTTP 400 with `Abitudine di sistema.`.

Home returns gamification data: XP = steps × 10 + objectives × 50 + archived projects × 200 + custom habit checks × 5; level progression uses `100 * (level - 1)^2`; titles are Novizio, Esploratore, Costruttore, Stratega, Maestro, Leggendario; daily XP goal is 100; activity streak and active/unlocked value are included.

## Consequences

- Existing databases need no manual migration; startup initialization adds columns and defaults.
- API contracts are extended while existing routes, auth, and Italian error messages remain compatible.
- The frontend surfaces ranking, daily limits, system habits, and XP in the home, projects, habits, and settings pages.
