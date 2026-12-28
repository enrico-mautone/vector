# Contributing

## Build, test, and checks

Run these commands from the repository root:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
```

Install the binary for manual checks with `cargo install --locked --path .`.

## Preserving original behavior

A change must keep the original Vector 1.0.0 behavior that this project reproduces.
Before changing a route, message, response shape, schema table, MIME type, or CLI output, verify the expected behavior against the compatibility contract and the existing tests, and add a test that proves the preserved behavior.

## Known differences

Every known difference from the original behavior must be recorded in [docs/compatibility.md](docs/compatibility.md) with its limitation or gap identifier.
A change that introduces a difference without an entry there is incomplete.

## Commits and releases

Keep changes focused and commit source, tests, and documentation together.
Do not tag or publish a release without maintainer approval.
