# 04 - Security

Spotiform holds access to your Spotify account. Treat that like a password.

## 1. Secrets

| Secret                | Where it lives                                         | Never                                                                       |
| --------------------- | ------------------------------------------------------ | --------------------------------------------------------------------------- |
| Spotify refresh token | OS keychain (`keyring` crate)                          | Disk, logs, DB, UI, git                                                     |
| Spotify access token  | Rust memory only                                       | Disk, logs, UI                                                              |
| Last.fm API key       | OS keychain                                            | Git, logs, UI                                                               |
| Spotify Client ID     | `.env` (not committed); `.env.example` committed empty | The ID is public by design. Still keep it out of git, to keep habits clean. |

- There is **no client secret**. Auth is PKCE. If anyone proposes adding one, the answer is no.
- `.gitignore` covers `.env`, `*.db` and `target/`. Add a pre-commit secret scan (e.g. `gitleaks`) to CI.
- Logs never contain tokens, keys, auth codes or full URLs with query strings.

## 2. Auth

- Use Authorization Code + PKCE (S256). Generate a fresh `code_verifier` and `state` from the OS CSPRNG every time.
- The redirect is `http://127.0.0.1:<random port>/callback`. The listener binds only to 127.0.0.1, accepts exactly one request, checks `state`, and times out after 2 minutes.
- Request the minimum scopes. Adding a scope needs a proposal.
- Log out deletes the keychain entry and clears memory.

## 3. App boundary (Tauri)

- `capabilities/default.json` allows only our own commands. Don't use broad plugin permissions (shell, filesystem, HTTP from the webview).
- Use a strict CSP: `default-src 'self'; img-src 'self' https://i.scdn.co; connect-src ipc: http://ipc.localhost`.
- Treat all external data (track names, tags, provider responses) as untrusted. Render it as text and validate it in Rust.

## 4. Before merging anything that touches security

Changes to auth, tokens, network, capabilities, CSP or the database need this checklist:

- [ ] No secret added to code, config, logs or the database
- [ ] Inputs validated in Rust
- [ ] No new capability or scope without an approved proposal
- [ ] `cargo audit` and `npm audit` clean
- [ ] Changelog has a **Security** entry if behaviour changed

## 5. If something leaks

1. Revoke access at spotify.com/account/apps and rotate the Last.fm key.
2. Remove the secret from git history (`git filter-repo`) and force-push only after you've confirmed it.
3. Record what happened and the fix in the changelog under **Security**.
