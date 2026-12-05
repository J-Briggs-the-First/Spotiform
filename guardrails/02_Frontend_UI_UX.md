# 02 - Frontend, UI and UX

## 1. Structure

- One view per screen in `src/views/`. Shared pieces go in `src/lib/components/`, and only once a piece is used twice.
- `src/lib/components/ui/` holds shadcn-svelte components. They are our code (copied in, not a dependency), but keep edits to them minimal so they can be re-added cleanly.
- All backend calls go through `src/lib/api.ts`. Views never call `invoke()` directly.
- Keep state local to the component. Use a Svelte store only for state shared by more than one view (e.g. current user, active playlist).
- The approved UI stack is **Tailwind CSS v4 + shadcn-svelte** (built on Bits UI) with **Lucide** icons. See `docs/2026_12_05-UI_Theme_And_Components.md`. Adding any other UI or CSS library needs an approved proposal.
- Add components with the CLI only, and only when a screen needs them: `npx shadcn-svelte@latest add <name>`.

## 2. Styling

- Use Tailwind utility classes in markup. Use the theme tokens (`bg-background`, `text-muted-foreground`, `bg-primary`...), never raw colours like `bg-green-500` or hex values.
- Colours, radius and fonts are defined once, as CSS variables in `src/app.css` (`:root` for light, `.dark` for dark). The brand green comes from the logo.
- **Dark theme is the default.** The toggle in the header switches to light, and the choice is remembered locally (`mode-watcher`). Every screen must look right in both themes.
- Layout must work from 360px wide (future mobile) to full desktop.
- No inline `<style>` injection or `style="..."` strings built at runtime. The CSP blocks them. Component `<style>` blocks and Tailwind classes are fine.

## 2a. Design references

- Inspiration: [Awwwards](https://www.awwwards.com) for layout and motion ideas, and [Mobbin](https://mobbin.com) for real-world flows (onboarding, lists, settings, empty states).
- When a proposal changes a screen or flow, link the 1 to 3 references it borrows from, and say what is taken from each.
- Borrow patterns, not branding. No copied assets, and nothing that imitates Spotify's own app.
- Motion stays subtle (150 to 250 ms) and respects `prefers-reduced-motion`.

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
- Colour contrast is at least WCAG AA (4.5:1 for text) in **both** themes. Text on the brand green uses the dark ink colour (`text-primary-foreground`), never white.
- Images (covers) have `alt` text, or `alt=""` when they're decorative.

## 5. Security in the UI

- Never use `{@html}` with data from Spotify or outside APIs. Track and playlist names are untrusted text.
- Don't load remote scripts, fonts or iframes. Cover images from `i.scdn.co` are the only allowed remote content. They're listed in the CSP in `tauri.conf.json`.
- The UI never receives tokens or API keys. If a feature seems to need one, the work belongs in Rust.

## 6. Changing the UI

- Small visual tweaks follow the normal small-change flow.
- Changes to navigation, new screens or a changed user flow need a proposal with a simple wireframe. A mermaid flowchart or ASCII sketch is enough.
