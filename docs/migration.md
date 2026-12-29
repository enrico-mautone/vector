# Migration from Vector 1.0.0

This guide replaces the original Node.js Vector service and its `create-user` script with the Rust `vector` binary.

## Installation

Build and install the binary from the repository root:

```sh
cargo install --locked --path .
```

The original required Node.js and `npm install`. The Rust binary is self-contained, including the embedded Leptos/WASM frontend bundle, and only needs a reachable PostgreSQL database. Frontend source changes are built separately with Trunk; see the README development section.

## Executable names

| Original | Rust |
| --- | --- |
| `node src/server.js` | `vector` |
| `node scripts/create-user.js <email> <password>` | `vector create-user <email> <password>` |

## Configuration and data paths

The original read `.env` from the working directory and served the built frontend from `public/`.
The Rust binary loads `.env` from the working directory with the same environment precedence rule and embeds the original `public/` assets in the executable; no frontend directory is needed at runtime.
No JSON data files are read or migrated: like the original service, all state lives in PostgreSQL.

## Environment variables

| Variable | Meaning |
| --- | --- |
| `DATABASE_URL` | PostgreSQL connection string; required by `vector` and `vector create-user` |
| `JWT_SECRET` | HMAC secret used to sign and verify login tokens; required by `vector` |
| `PORT` | HTTP listen port; optional, default `3000` |

The database schema is created and updated on startup with the same seven tables and columns as the original, so an existing Vector database can be used without a data migration.

## Return to the original

Stop the `vector` process, restore the original environment variables, and start the original service with `node src/server.js`.
Both implementations share the same PostgreSQL schema, so no database rollback is needed; to roll back a binary deployment, stop the Rust service and start the original Node process pointed at the same `DATABASE_URL`.
