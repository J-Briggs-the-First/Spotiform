# 03 - Backend and Database

## 1. Backend structure (Rust, `src-tauri/src/`)

| File / folder | Owns                                                                                     |
| ------------- | ---------------------------------------------------------------------------------------- |
| `commands.rs` | The **only** functions the UI can call. Thin: validate input, call a module, map errors. |
| `auth.rs`     | PKCE, loopback login, token refresh, keychain.                                           |
| `spotify.rs`  | All Spotify HTTP calls, pagination, 429/`Retry-After`, quota errors.                     |
| `db.rs`       | SQLite connection, migrations, queries.                                                  |
| `taste/`      | Pure rules for mood, genre and discover. No network calls.                               |
| `providers/`  | One file per outside source, each behind a common trait.                                 |

## 2. Adding or changing a command

1. Add the function in `commands.rs`, returning `Result<T, AppError>`.
2. Validate every argument. IDs must match `^[A-Za-z0-9]{22}$`, lengths must be bounded, and enums must be explicit.
3. Register it in `main.rs` **and** allow it in `capabilities/default.json`. If a command isn't listed there, the UI can't call it.
4. Add the typed wrapper in `src/lib/api.ts`.
5. Add a unit test for the logic behind it.

## 3. Spotify API rules

- Use only the current endpoints (`/playlists/{id}/items`, `POST /me/playlists`, `/me/library`). Before using any endpoint, check the [Feb 2026 migration guide](https://developer.spotify.com/documentation/web-api/tutorials/february-2026-migration-guide).
- Don't use `/recommendations`, `/audio-features` or related artists. They return 403 for this app.
- Cache before you call. Check SQLite first, and fetch from Spotify only what's missing or stale.
- Honour `Retry-After` on 429. Stop and report on `QUOTA_EXCEEDED`. Don't retry blindly.
- Before every playlist write, save a snapshot of the current item list to the database.

## 4. Outside providers

- Every provider implements the same trait. A provider failing must never break the app: return "no data" and move on.
- Throttle every provider: at most 1 request per second unless its docs allow more.
- Send only IDs or artist names. Never send tokens, user IDs or account details.
- A new provider needs a proposal covering licence, terms of use, data sent, and rate limits.

## 5. Database (SQLite)

- **Migrations only.** Schema changes go in a new file, `src-tauri/migrations/NNNN_description.sql`. Never edit a migration that has already shipped.
- Migrations run automatically at start-up inside a transaction. A failure aborts start-up with a clear message and doesn't run half-applied.
- **Parameterised queries only** (`?1`, `?2`). Never build SQL with `format!` or string concatenation.
- Use foreign keys (`PRAGMA foreign_keys = ON`) and WAL mode.
- The database is a **cache**. Everything in it can be rebuilt from Spotify and the providers, except undo snapshots and settings. Back up the database before any destructive migration.
- No tokens, keys or secrets in the database. Ever.
- Database file location: the platform app-data directory, e.g. `~/.local/share/spotiform/spotiform.db` on Linux, created with user-only permissions (0600).

## 6. Vulnerabilities and dependencies

- CI runs `cargo audit` and `npm audit --audit-level=high`, and a failure blocks the merge.
- Dependabot (or Renovate) opens weekly update PRs. Security updates are merged first.
- When an advisory affects us:
  1. Assess whether the vulnerable code path is reachable.
  2. Patch or upgrade on a `security/` branch.
  3. Add a **Security** entry in the changelog.
  4. Release a patch version.
- Pin exact versions in `Cargo.lock` and `package-lock.json`, and commit both lock files.
