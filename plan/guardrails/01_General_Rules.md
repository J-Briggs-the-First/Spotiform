# 01 - General Rules

These rules apply to every change in Spotiform, whether a person or an AI assistant makes it. If a rule here conflicts with a convenience, the rule wins. If a rule is wrong, change it through a proposal (section 3). Don't ignore it.

## 1. Principles

1. **Simple first.** Pick the smallest change that solves the problem. Don't add abstractions, layers or dependencies "for later".
2. **Readable over clever.** Use short functions, clear names and early returns. A comment explains _why_, never _what_.
3. **One responsibility per file.** If a file needs a table of contents, split it.
4. **No dead code.** Don't leave code commented out or functions unused. Git keeps the history.
5. **Security is not optional.** Read `04_Security.md` before touching auth, network, storage or the UI-to-backend boundary.

## 2. Writing new code

- **Where code goes:**
  - UI goes in `src/`.
  - Everything that touches the network, tokens, keys or the database goes in `src-tauri/src/`.
  - The UI never calls an HTTP API directly.
- **Before adding a dependency,** answer three questions in the PR:
  - What does it do that ~30 lines of our own code can't?
  - Is it maintained (released in the last 12 months)?
  - What's its licence?

  Prefer the standard library.

- **Tests:**
  - Every new pure function (taste rules, dedupe, merge, PKCE helpers) gets a unit test.
  - UI views don't need tests in the MVP.
- **Errors:**
  - Rust returns `Result<T, AppError>`. No `unwrap()` or `expect()` outside tests and `main` setup.
  - The UI shows a plain-language message for each error.
- **Formatting:** `cargo fmt`, `cargo clippy -- -D warnings`, `npm run lint` and `npm run format` must pass.

## 3. Proposed changes

A change is **small** if it touches fewer than ~5 files and doesn't change behaviour that a user sees, a data format, a dependency or security. Everything else is **large**.

```mermaid
flowchart TD
  A[Idea / issue] --> B{Small?}
  B -- yes --> C[Branch, change, test]
  B -- no --> D[Write proposal in docs/YYYY_MM_DD-Name.md]
  D --> E{Owner approves?}
  E -- no --> F[Revise or drop]
  E -- yes --> C
  C --> G[Update README + changelog]
  G --> H[Pull request, CI green]
  H --> I[Owner merges]
```

A proposal in `docs/` has these headings, and nothing more:

- **Problem**
- **Proposed change**, with a mermaid diagram if it changes flow or structure
- **Alternatives considered**, one line each
- **Risks and security impact**
- **Rollback plan**

Nothing large is built until the owner approves the proposal. AI assistants must stop and ask rather than assume approval.

## 4. Making changes

- **Branches:** `feat/short-name`, `fix/short-name`, `docs/short-name`, `chore/short-name`. Never commit straight to `main`.
- **Commits:** [Conventional Commits](https://www.conventionalcommits.org) (`feat:`, `fix:`, `docs:`, `refactor:`, `chore:`, `security:`). One logical change per commit.
- **Every PR, in the same PR:**
  - [ ] Code and tests
  - [ ] `changelogs/YYYY_MM_DD-Change_Log.md` updated. Create the file only if it's the first change that day.
  - [ ] `README.md` updated if setup, features, commands or structure changed
  - [ ] `docs/` updated if design changed. Extend the existing file on the topic rather than creating a new one.
  - [ ] CI green
- **Changelog format:**

```markdown
# 2026_12_05 - Change Log

## Added

- Login with Spotify (PKCE, keychain storage).

## Changed

## Fixed

## Security
```

## 5. Versioning and releases

- Use SemVer: `0.x` until the feature set is stable.
- To release: tag `vX.Y.Z` on `main`. CI then builds the AppImage and .deb.
