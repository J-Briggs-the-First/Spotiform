# 02 - Frontend, UI and UX

## 1. Structure

- One view per screen in `src/views/`. Shared pieces go in `src/lib/components/`, and only once a piece is used twice.
- All backend calls go through `src/lib/api.ts`. Views never call `invoke()` directly.
- Keep state local to the component. Use a Svelte store only for state shared by more than one view (e.g. current user, active playlist).
- Don't use any UI framework or CSS library without an approved proposal.

## 2. Styling

- Use CSS variables for colours, spacing and fonts, defined once in `src/app.css`.
- Support light and dark mode, following the system setting.
- Layout must work from 360px wide (future mobile) to full desktop.

## 3. UX rules

1. **Preview before write.** Every action that changes Spotify shows what will happen first, e.g. "Remove 12 duplicates from _Road Trip_?"
2. **Undo.** After every write, show an "Undo" action that is available until the next write to that playlist.
3. **Never block silently.** Any action over 300 ms shows progress. Long syncs show a count, e.g. "Synced 420 / 1,300 liked songs".
4. **Plain-language errors** that say what to do next. For example: "Spotify is rate-limiting us, retrying in 30 s." Not "Error 429".
5. **Empty states** explain what to do. For example: "No playlists yet. Create one."
6. Use the Spotify names people know: Liked Songs, playlists, artists.

## 4. Accessibility

- Every action works by keyboard, and focus is visible.
- Use real `<button>`, `<label>` and `<input>` elements. No clickable `<div>`s.
- Colour contrast is at least WCAG AA (4.5:1 for text).
- Images (covers) have `alt` text, or `alt=""` when they're decorative.

## 5. Security in the UI

- Never use `{@html}` with data from Spotify or outside APIs. Track and playlist names are untrusted text.
- Don't load remote scripts, fonts or iframes. Cover images from `i.scdn.co` are the only allowed remote content. They're listed in the CSP in `tauri.conf.json`.
- The UI never receives tokens or API keys. If a feature seems to need one, the work belongs in Rust.

## 6. Changing the UI

- Small visual tweaks follow the normal small-change flow.
- Changes to navigation, new screens or a changed user flow need a proposal with a simple wireframe. A mermaid flowchart or ASCII sketch is enough.
