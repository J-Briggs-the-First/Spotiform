# 2026_12_05 - UI Theme and Components

Status: **Done.** This change adds the UI stack, a dark theme by default with a toggle, and the "Playlist in play" logo.

## Decision: Tailwind v4 + shadcn-svelte

shadcn/ui is React-only. Its Svelte port, **shadcn-svelte**, gives us the same components and look, written for Svelte 5 and built on **Bits UI**.

| Option                          | Verdict                                                                                                                                                                                                                                                                                 |
| ------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **shadcn-svelte + Tailwind v4** | ✅ Chosen. Components are copied into `src/lib/components/ui/`, so there's no runtime UI dependency to fight. Bits UI handles the parts that are hard to get right: focus traps, keyboard navigation and ARIA for dialogs, menus, comboboxes and toasts. Theming is just CSS variables. |
| Plain CSS (what we had)         | Fine for one screen. But we would have to hand-build accessible dialogs, dropdowns, toasts (for undo) and a command palette, which is more code and more bugs.                                                                                                                          |
| Skeleton / Flowbite-Svelte      | Bigger, more opinionated libraries with less control over the markup.                                                                                                                                                                                                                   |
| Bits UI on its own, unstyled    | Viable, but we'd restyle everything that shadcn-svelte already styles well.                                                                                                                                                                                                             |

Tailwind is the cost. It's a build-time tool only and ships no runtime code. Its utility classes stay readable as long as we use the theme tokens (see guardrails 02).

### Components we expect to use

| Now      | Step 3 to 5 (v0.1)                                                                                                                           | v0.2                                                                                 |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| `button` | `table` or `scroll-area`, `dialog`/`alert-dialog` (confirm writes), `sonner` (undo toasts), `dropdown-menu`, `input`, `checkbox`, `skeleton` | `tabs`, `badge` (genres/moods), `slider` (mood thresholds), `command` (quick search) |

Each one is added with `npx shadcn-svelte@latest add <name>` only when a screen needs it.

## Theme

```mermaid
flowchart LR
  BOOT["index.html<br/>&lt;html class='dark'&gt;"] --> MW["ModeWatcher<br/>defaultMode=dark"]
  MW -->|"saved choice in localStorage"| CLASS{".dark on &lt;html&gt;?"}
  CLASS -- yes --> DARK[".dark tokens"]
  CLASS -- no --> LIGHT[":root tokens"]
  TOGGLE["ThemeToggle (header)"] -->|toggleMode| MW
```

- Tokens live in `src/app.css`: `:root` for light, `.dark` for dark, plus Tailwind's `@theme inline` mapping (`bg-background`, `text-primary`...).
- The brand green comes from the logo: `#3EE07F` (dark) and `#14A45A` (light), with ink `#0B2618` as text on green, for AA contrast.
- `index.html` starts with `class="dark"` so there's no white flash. `mode-watcher` runs with `disableHeadScriptInjection` and `disableTransitions={false}`, because both of those features inject inline script or style, which our CSP blocks.

```svelte
<!-- App.svelte -->
<ModeWatcher defaultMode="dark" disableHeadScriptInjection disableTransitions={false} />
```

## Logo

"Playlist in play": a green rounded badge with three playlist bars shaped like a play arrow.

- `src/assets/logo.svg` is used in the app.
- `docs/assets/logo.svg` is used in the README.
- `src-tauri/icons/` holds the full Tauri icon set: Linux, Windows, macOS, plus Android/iOS for later.
- `public/favicon.png` is the window/dev favicon.

## Design references

[Awwwards](https://www.awwwards.com) and [Mobbin](https://mobbin.com) are the inspiration sources. How to use them is in `guardrails/02_Frontend_UI_UX.md`, section 2a.
