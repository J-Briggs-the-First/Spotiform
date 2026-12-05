# 2026_12_05 - Change Log

## Added

- Approved plan in `/plan` (read-only snapshot) and living copy in `/docs/2026_12_05-Initial_Plan.md`.
- `/guardrails`: general rules, frontend UI/UX, backend and database, security.
- Project scaffold: Tauri 2 + Svelte 5 + TypeScript + Vite, with a placeholder login screen.
- Tooling: ESLint, Prettier, svelte-check, Vitest, rustfmt, clippy.
- CI (`.github/workflows/ci.yml`): lint, type check, tests, `cargo audit`, `npm audit`, secret scan, and a Linux `.deb`/`.AppImage` build.
- Dependabot for npm, Cargo and GitHub Actions.
- `README.md`, `CLAUDE.md`, `.env.example`.
- UI stack: Tailwind CSS v4 + shadcn-svelte (`button` component), Lucide icons, `components.json`.
- Dark theme by default, with a light/dark toggle in the header (`mode-watcher`). The choice is remembered.
- "Playlist in play" logo: shown in the app and README, full Tauri icon set, favicon.
- `docs/2026_12_05-UI_Theme_And_Components.md`: UI library decision, theme and logo.

## Changed

- `guardrails/02_Frontend_UI_UX.md`: approved UI stack, token-only colours, dark-first rule, design references (Awwwards, Mobbin).
- Plan (`docs/`): styling row and folder structure updated for Tailwind + shadcn-svelte.

## Security

- Strict Content Security Policy. Only `i.scdn.co` (Spotify cover art) is allowed as remote content.
- The UI has core permissions only. No shell, filesystem or HTTP access from the webview.
