<p align="center"><img src="docs/assets/logo.svg" alt="Spotiform logo" width="120" /></p>

# Spotiform

A personal desktop app for managing your Spotify playlists and building new ones from your tastes: mood, genre and new artists. Linux first, with Windows, macOS and mobile later.

**Status:** v0.1 in progress. Step 1 (scaffold, UI stack, dark theme, logo) is done. Login comes next.

## Tech stack

Tauri 2 · Rust · Svelte 5 · TypeScript · Vite · Tailwind CSS v4 · shadcn-svelte · SQLite (planned).

The app is dark by default, with a light/dark toggle in the header. UI decisions are in [docs/2026_12_05-UI_Theme_And_Components.md](docs/2026_12_05-UI_Theme_And_Components.md). See [docs/2026_12_05-Initial_Plan.md](docs/2026_12_05-Initial_Plan.md).

## Prerequisites (Linux)

- Node.js 22+ and npm
- Rust (stable) via [rustup](https://rustup.rs)
- System libraries (Debian/Ubuntu):

```bash
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev build-essential
```

- A keyring service such as GNOME Keyring or KWallet. Most desktops already have one.

## Setup

```bash
git clone <your-repo-url> spotiform && cd spotiform
npm install
cp .env.example .env   # add your Spotify Client ID (from step 2 onward)
```

Spotify app setup (needed from step 2):

1. Create an app at the [Spotify Developer Dashboard](https://developer.spotify.com/dashboard) and select **Web API**.
2. Add the redirect URI `http://127.0.0.1/callback`. Use `127.0.0.1`, not `localhost`.
3. Copy the Client ID into `.env`. There is no client secret. Spotiform uses PKCE.

## Commands

| Command                                       | What it does                                                         |
| --------------------------------------------- | -------------------------------------------------------------------- |
| `npm run tauri dev`                           | Run the app with hot reload                                          |
| `npm run tauri build`                         | Build `.deb` and `.AppImage` into `src-tauri/target/release/bundle/` |
| `npm run lint`                                | ESLint + Prettier check                                              |
| `npm run format`                              | Format all files                                                     |
| `npm run check`                               | TypeScript / Svelte type check                                       |
| `npm test`                                    | Frontend unit tests (Vitest)                                         |
| `cd src-tauri && cargo test`                  | Backend unit tests                                                   |
| `cd src-tauri && cargo clippy -- -D warnings` | Rust lint                                                            |

## Project layout

| Path          | Purpose                                                                                               |
| ------------- | ----------------------------------------------------------------------------------------------------- |
| `src/`        | Svelte UI. Views in `src/views/`, backend wrappers in `src/lib/api.ts`.                               |
| `src-tauri/`  | Rust backend: auth, Spotify API, database.                                                            |
| `docs/`       | Living design docs, named `YYYY_MM_DD-Simple_Change_Description.md`.                                  |
| `changelogs/` | `YYYY_MM_DD-Change_Log.md`, only on days with changes.                                                |
| `guardrails/` | Rules for code, changes, proposals, UI/UX, backend, database, security. **Read before contributing.** |
| `plan/`       | The approved original plan. A read-only snapshot.                                                     |

## Roadmap

- **v0.1:** login, browse/edit/create playlists, remove duplicates, merge, undo, library sync.
- **v0.2:** taste engine with genre, mood and discover playlists.

## Security

No client secret is used. The refresh token is stored in the OS keychain, and the UI never sees tokens. See [guardrails/04_Security.md](guardrails/04_Security.md).
