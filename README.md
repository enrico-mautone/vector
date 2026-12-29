# Vector

Vector is a personal focus and habit command center with a Rust/axum HTTP API, PostgreSQL persistence, and a Rust-compiled Leptos/WASM web interface embedded in the binary.

The product helps you decide what to do today:

- Projects declare their value in dollars. Higher-value projects come first, with urgency, effort, and manual order as tie-breakers.
- Each project holds ordered objectives and steps. Home shows the single next step to work on today.
- Two system habits ("Avanza sui progetti" and "Definisci obiettivi") are derived from project activity and are read-only; custom habits can be added, edited, and deleted.
- Gamification tracks XP, levels, daily goal, activity streak, and value unlocked.
- Settings control the priority gates (`enforcePriorityOrder` / "Lo devi fare!!!!" and `limitDailyTasksByPriority` / "Non esagerare!!"), theme, and session.

## Compatibility

[The compatibility document](docs/compatibility.md) describes the reconstructed original behavior and its limitations.
The frontend and product extensions now replace the old React bundle; see [docs/adr/0005-leptos-wasm-frontend.md](docs/adr/0005-leptos-wasm-frontend.md).

## Installation

Download an archive from the releases page, or build from source:

```sh
cargo install --locked --path .
```

## Usage

Set the required environment variables or place them in a `.env` file:

```sh
DATABASE_URL=postgresql://user:password@host:5432/vector
JWT_SECRET=replace-with-a-long-random-secret
PORT=3000
```

Create or update a login user:

```sh
vector create-user alice@example.com 'a-strong-password'
```

Start the HTTP server, which initializes the database schema and serves both the API and the web interface:

```sh
vector
```

The service listens on `PORT` (default `3000`). Open `http://localhost:3000` in a browser and sign in with the created user.

## Migration from the original

[The migration guide](docs/migration.md) describes the replacement of Vector 1.0.0.

## Documentation

- API: `cargo doc --open`.
- Design: [docs/design.md](docs/design.md) and the [decision records](docs/adr/).
- Changes: [CHANGELOG.md](CHANGELOG.md).

## Development

The web interface lives in `crates/vector/web` as a standalone Leptos 0.8 CSR package and is built with [Trunk](https://trunkrs.dev/). Trunk writes the hashed HTML, CSS, JS, and WASM bundle into `crates/vector/public`, which the server embeds at compile time with `include_dir!`.

```sh
# One-time setup
rustup target add wasm32-unknown-unknown
cargo install trunk --locked

# Build the frontend bundle into crates/vector/public
cd crates/vector/web
trunk build

# Backend checks (repository root)
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps

# Frontend checks
cd crates/vector/web
cargo fmt --check
cargo clippy --target wasm32-unknown-unknown -- -D warnings
```

Commit the rebuilt `crates/vector/public` bundle together with frontend source changes. The `public/` output is the embedded product asset; `crates/vector/web/target/` is ignored.

[CONTRIBUTING.md](CONTRIBUTING.md) gives the contribution rules.
[SECURITY.md](SECURITY.md) gives the vulnerability report channel.

## License

Vector uses the MIT license. [LICENSE](LICENSE) gives the full text.
