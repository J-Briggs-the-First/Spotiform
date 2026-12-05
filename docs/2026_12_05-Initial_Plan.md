# 2026_12_05 - Initial Plan

Status: **Approved 2026-12-05. Step 1 (scaffold) done.** This is the living copy; the original approved version is kept unchanged in `/plan`.

## 1. Goal and decisions

Spotiform is a personal desktop app, Linux first, then Windows/macOS, then Android/iOS. It connects to your Spotify account and does two things:

- browses, cleans up and edits your playlists
- builds new playlists from your tastes: **mood**, **genre** and **new artists**

| Decision         | Answer                                                                                                                         |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| Spotify Premium  | Yes. This is required for a Development Mode app.                                                                              |
| Users            | Just you. Development Mode is enough, so no Extended Quota application is needed.                                              |
| Languages        | Rust + TypeScript.                                                                                                             |
| Docs naming      | `docs/YYYY_MM_DD-Simple_Change_Description.md`, e.g. `2026_12_05-Initial_Plan.md`.                                             |
| Changelogs       | `changelogs/YYYY_MM_DD-Change_Log.md`. Written only on days something changes. Several changes on one day go in the same file. |
| Taste priorities | Mood, genre and finding new artists all matter equally.                                                                        |
| Guardrails       | `/guardrails` folder with clear rules for code, changes, proposals, UI/UX, backend, database and security.                     |

## 2. Spotify API constraints that shape the design (checked Dec 2026)

| Constraint                                                                                                                                                                      | Effect on Spotiform                                                                                                       |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| Since Nov 2024, new apps get **403** on `/recommendations`, `/audio-features`, `/audio-analysis`, related artists, and featured/category playlists.                             | Spotify gives no mood data (energy, valence, tempo) and no "similar artists". Both come from outside sources (section 4). |
| **Development Mode** (Feb 2026): the owner needs Premium, there's a cap of 5 users, and quota is shared across your developer account.                                          | This is fine for a personal app.                                                                                          |
| `/playlists/{id}/tracks` is now `/playlists/{id}/items`. Create playlists with `POST /me/playlists`. You can only read the contents of playlists you **own or collaborate on**. | Build against the new endpoints only.                                                                                     |
| Batch `GET /tracks` and `/artists` are removed. Track/artist `popularity` and artist `followers` are removed. Artist `genres` is still present, but it's often empty.           | Cache everything locally. Get genres from several sources.                                                                |
| Search `limit` max is **10**.                                                                                                                                                   | Discovery resolves artist names to Spotify IDs a few at a time, and caches the results.                                   |
| Library saves moved to `PUT/DELETE /me/library` (URIs).                                                                                                                         | Use one generic library call.                                                                                             |
| Redirect URIs must be HTTPS, or HTTP **only on `127.0.0.1` / `[::1]`**. `localhost` is rejected. Loopback can use a dynamic port.                                               | Log in through a one-shot listener on `http://127.0.0.1:<random>/callback`.                                               |
| Public clients must use Authorization Code + **PKCE**.                                                                                                                          | No client secret exists anywhere.                                                                                         |
| A 429 response with `"reason": "QUOTA_EXCEEDED"` means quota, not a rate limit.                                                                                                 | The client honours `Retry-After` and shows quota errors clearly.                                                          |

## 3. Tech stack

| Layer       | Choice                                                                                                     | Why                                                                                                             |
| ----------- | ---------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| App shell   | **Tauri 2**                                                                                                | One codebase for desktop and mobile. Small binaries and a strict permission model.                              |
| UI          | **Svelte 5 + TypeScript + Vite**                                                                           | The least boilerplate, and easy to read.                                                                        |
| Styling     | **Tailwind CSS v4 + shadcn-svelte** (Bits UI), Lucide icons, `mode-watcher`                                | Accessible, copy-in components. Dark by default with a toggle. See `2026_12_05-UI_Theme_And_Components.md`.     |
| Backend     | **Rust**                                                                                                   | Owns auth, tokens, every network call, and the database.                                                        |
| Secrets     | OS keychain via the `keyring` crate (Secret Service: GNOME Keyring or KWallet)                             | Holds the Spotify refresh token and the Last.fm API key. Never stored in plain text.                            |
| Database    | **SQLite via `rusqlite`** (bundled), plus plain SQL migration files                                        | Caches tracks, artists, tags and features, so taste queries are fast and cheap on quota. The UI cannot run SQL. |
| HTTP        | `reqwest`                                                                                                  | Standard and well maintained.                                                                                   |
| Tests       | `cargo test`, Vitest                                                                                       | Built in.                                                                                                       |
| Lint/format | `rustfmt`, `clippy`, Prettier, ESLint                                                                      | Standard.                                                                                                       |
| CI          | One GitHub Actions workflow that runs lint, test, `cargo audit`, `npm audit`, and builds the AppImage/.deb | Simple.                                                                                                         |

### Architecture

```mermaid
flowchart LR
  UI[Svelte UI] -- "invoke(command)" --> CMD[Rust commands]
  CMD --> AUTH[auth.rs<br/>PKCE + keychain]
  CMD --> SP[spotify.rs]
  CMD --> TASTE[taste/<br/>mood, genre, discover]
  TASTE --> PROV[providers/<br/>lastfm, reccobeats, listenbrainz]
  SP --> DB[(SQLite cache)]
  TASTE --> DB
  SP -- "Bearer token" --> SAPI[(Spotify Web API)]
  PROV -- "IDs / names only" --> EXT[(Outside music APIs)]
```

The UI never sees a token or a key, and it never writes SQL. It calls a small, named set of Rust commands.

### Login flow

```mermaid
sequenceDiagram
  participant R as Rust backend
  participant B as System browser
  participant S as Spotify accounts
  R->>R: code_verifier + state, listen on 127.0.0.1:random
  R->>B: Open authorize URL (code_challenge, state, scopes)
  B->>S: You approve
  S->>B: Redirect to 127.0.0.1:port/callback?code&state
  B->>R: Listener checks state, takes code, shuts down
  R->>S: POST /api/token (code + verifier)
  S->>R: access + refresh token
  R->>R: Refresh token goes to the keychain, access token stays in memory
```

Scopes: `playlist-read-private`, `playlist-read-collaborative`, `playlist-modify-private`, `playlist-modify-public`, `user-library-read`, `user-library-modify`, `user-top-read`, `user-read-recently-played`.

## 4. Taste engine: mood, genre, new artists

Spotify no longer gives this data to new apps, so each signal comes from a source that still works. Each source sits behind one small Rust trait, so a source that dies can be swapped without touching the rest.

| Signal          | Primary source                                                                                     | Fallback                                                               | Notes                                                                                                                                         |
| --------------- | -------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| **Genre**       | Spotify artist `genres`                                                                            | Last.fm `artist.getTopTags`                                            | Tags are normalised to lowercase, and a small alias map handles cases like "hip hop" vs "hip-hop".                                            |
| **Mood**        | ReccoBeats audio features by Spotify track ID (energy, valence, danceability, tempo, acousticness) | Last.fm `track.getTopTags` mood tags (chill, sad, happy, energetic...) | ReccoBeats is free with no key, but it's a third party with unpublished limits. Calls are throttled and every result is cached.               |
| **New artists** | Last.fm `artist.getSimilar` from your top artists                                                  | ListenBrainz similar artists                                           | Artists you already listen to or have liked are filtered out. Names are resolved to Spotify with search, then the artist's tracks are picked. |

```mermaid
flowchart LR
  SEED[Your data:<br/>top, liked, recent] --> ENRICH[Enrich + cache<br/>genres, tags, features]
  ENRICH --> RULES[Rules:<br/>mood / genre / discover]
  RULES --> PREVIEW[Preview in UI]
  PREVIEW -- "you confirm" --> WRITE[Create or update<br/>Spotify playlist]
```

Moods are simple, readable rules over cached features. For example:

```rust
// taste/mood.rs (illustrative)
pub enum Mood { Chill, Happy, Sad, Energetic, Focus }

pub fn matches(m: Mood, f: &Features) -> bool {
    match m {
        Mood::Chill     => f.energy < 0.45 && f.acousticness > 0.3,
        Mood::Happy     => f.valence > 0.6 && f.energy > 0.5,
        Mood::Sad       => f.valence < 0.35,
        Mood::Energetic => f.energy > 0.75 && f.tempo > 115.0,
        Mood::Focus     => f.energy < 0.6 && f.speechiness < 0.1,
    }
}
```

Privacy: outside sources only receive Spotify track/artist IDs or artist names. They never receive your tokens or account details. Each source can be turned off in Settings.

## 5. Features

### MVP (v0.1)

1. Log in and log out (PKCE, keychain).
2. Playlist list and playlist detail, with sort and filter.
3. Edit a playlist: rename, change the description, set public/private, add, remove and reorder tracks.
4. Create a playlist, empty or from selected tracks.
5. Clean-up: remove duplicates, merge playlists.
6. Undo the last change, using a local snapshot taken before every write.
7. Sync your library into the cache: playlists you own, liked songs, top tracks/artists, recently played.

### v0.2: Taste engine

8. Genre playlists from your liked songs and top tracks.
9. Mood playlists (Chill, Happy, Sad, Energetic, Focus).
10. Discover: new-artist playlists seeded from your top artists.
11. "Top tracks" and "Deep cuts" quick playlists.
12. Every generated playlist is shown as a preview before anything is written to Spotify.

### Later

- Saved, re-runnable smart playlists with a monthly refresh.
- Mixing filters, for example "chill + indie + new artists".
- Optional AI helper that turns a description into rules (opt-in, needs an API key).
- CSV/JSON export, import and backups.
- Windows/macOS builds, then Android/iOS. Mobile needs an app-link redirect instead of loopback.
- Flatpak and auto-update.

## 6. Folder and file structure

```
spotiform/
├── README.md                       # what, setup, run, build; updated with every change
├── CLAUDE.md                       # AI assistants must follow /guardrails
├── components.json                 # shadcn-svelte CLI config
├── .env.example                    # SPOTIFY_CLIENT_ID= (public ID, no secrets)
├── .gitignore                      # .env, target/, node_modules/, dist/, *.db
├── package.json, vite.config.ts, tsconfig.json, svelte.config.js
├── eslint.config.js, .prettierrc
├── index.html                      # Vite entry
├── plan/                           # approved plan + guardrails, read-only snapshot
├── docs/
│   └── 2026_12_05-Initial_Plan.md
├── changelogs/
│   └── 2026_12_05-Change_Log.md    # only on days with changes
├── guardrails/
│   ├── 01_General_Rules.md         # new code, changes, proposed changes, commits
│   ├── 02_Frontend_UI_UX.md
│   ├── 03_Backend_And_Database.md
│   └── 04_Security.md
├── src/                            # Svelte UI (plain Svelte + Vite, no SvelteKit)
│   ├── main.ts
│   ├── app.css                     # Tailwind + theme tokens (light / dark)
│   ├── assets/logo.svg
│   ├── App.svelte
│   ├── lib/
│   │   ├── api.ts                  # typed wrappers over Rust commands
│   │   ├── types.ts
│   │   ├── utils.ts                # cn() helper for class names
│   │   └── components/
│   │       ├── ThemeToggle.svelte
│   │       └── ui/                 # shadcn-svelte components (added via CLI)
│   └── views/
│       ├── Login.svelte
│       ├── Playlists.svelte
│       ├── PlaylistDetail.svelte
│       ├── Taste.svelte            # v0.2
│       └── Settings.svelte
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json             # CSP lives here
│   ├── capabilities/default.json   # which commands the UI may call
│   ├── migrations/
│   │   └── 0001_init.sql
│   └── src/
│       ├── main.rs
│       ├── commands.rs             # the only surface the UI can reach
│       ├── auth.rs
│       ├── spotify.rs
│       ├── db.rs
│       ├── taste/                  # v0.2: mod.rs, mood.rs, genre.rs, discover.rs
│       └── providers/              # v0.2: lastfm.rs, reccobeats.rs, listenbrainz.rs
└── .github/
    ├── workflows/ci.yml
    └── dependabot.yml
```

The guardrails files are standing rules, so they aren't dated. Changes to them are recorded in the changelog.

## 7. Delivery steps (after approval)

1. Scaffold: Tauri + Svelte, README, CLAUDE.md, docs, changelog, guardrails, `.env.example`, CI.
2. Auth (PKCE + keychain), with tests.
3. SQLite + sync, then read-only playlist views.
4. Writes: create, edit, reorder, remove, with snapshot/undo.
5. Clean-up tools. **v0.1 release (AppImage/.deb).**
6. Taste engine: providers, enrichment cache, genre, mood, discover. **v0.2.**

## 8. Setup you'll do before step 2

1. Create an app at the Spotify Developer Dashboard. Select **Web API**.
2. Add the redirect URI `http://127.0.0.1/callback`. No port is needed, because loopback allows a dynamic port.
3. Copy the Client ID into `.env`. There is no client secret to copy.
4. For v0.2, get a free Last.fm API key. The app stores it in the keychain on first run.

## Sources

- [Feb 2026 Web API migration guide](https://developer.spotify.com/documentation/web-api/tutorials/february-2026-migration-guide)
- [Jul 2026 quota update](https://developer.spotify.com/blog/2026-07-23-web-api-quota-updates)
- [Nov 2024 Web API changes](https://developer.spotify.com/blog/2024-11-27-changes-to-the-web-api)
- [Redirect URI rules](https://developer.spotify.com/documentation/web-api/concepts/redirect_uri)
- [Feb 2025 security requirements](https://developer.spotify.com/blog/2025-02-12-increasing-the-security-requirements-for-integrating-with-spotify)
- [ReccoBeats API overview](https://apis.io/providers/reccobeats/)
- [MetaBrainz on Spotify alternatives](https://blog.metabrainz.org/tag/spotify)
