# Vector

Vector is a Rust implementation of Vector 1.0.0, a personal focus and habit command center with a React web interface, an Italian-language HTTP API, and PostgreSQL persistence.

## Compatibility

The project reproduces the behavior of the original.
[The compatibility document](docs/compatibility.md) lists compatible features, incompatible features, and limitations.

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

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
```

[CONTRIBUTING.md](CONTRIBUTING.md) gives the contribution rules.
[SECURITY.md](SECURITY.md) gives the vulnerability report channel.

## License

Vector uses the MIT license. [LICENSE](LICENSE) gives the full text.
