# Getting Started

How to install the prerequisites, run PRism, test it and build it.

## Prerequisites

PRism is built on Tauri 2. Follow Tauri's [Prerequisites guide](https://tauri.app/start/prerequisites/) for your OS. The short version:

### macOS

- macOS 13.3 or later
- Xcode Command Line Tools: `xcode-select --install`
- Rust 1.92 or later: <https://rustup.rs>
- Node 26+ LTS (use `nvm`, `fnm`, or your package manager)
- pnpm 12+: `npx get-pnpm`, or `pnpm self-update` if you already have it

### Windows

- Windows 10 or later
- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the "Desktop development with C++" workload
- [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) (ships with Windows 11, install on 10)
- Rust 1.92 or later: <https://rustup.rs>
- Node 26+ LTS
- pnpm 12+

### Linux

- Linux with WebKitGTK 2.40 or later
- Standard build chain: `gcc`, `pkg-config`, `libssl-dev`
- WebKitGTK and dependencies - see [Tauri Linux prereqs](https://tauri.app/start/prerequisites/#linux)
- Rust 1.92 or later
- Node 26+ LTS
- pnpm 12+

## Clone and run

```bash
git clone git@github.com:cerinoligutom/PRism.git
cd PRism
pnpm install
pnpm dev          # the window in a browser, with made-up data
pnpm tauri:dev    # the real app
```

`pnpm dev` runs the window in a normal browser with the demo backend, so you can work on the interface without signing in to GitHub. `pnpm tauri:dev` builds the Rust core and opens the native window with the Vue UI hot-reloading from Vite.

## Window in a browser

`pnpm dev` serves the window at <http://localhost:5173>. Add `?demo=<name>` to the URL to choose which made-up state it shows; without it, it shows `default`. The names are in `src/api/demo/scenarios.ts`:

- `default`: a full inbox with every section and ask kind.
- `empty`: an account with no open pull requests.
- `quiet`: only pull requests in "Waiting for review or checks".
- `new`: no accounts and no pull requests.
- `first-sync`: a first sync in progress, with 12 of 30 pull requests loaded.
- `offline`: the last sync failed because there's no connection.
- `signed-out`: GitHub no longer accepts the account's sign-in.
- `limited`: GitHub is limiting requests, with 140 of 5,000 points left.
- `two-accounts`: two accounts, including a shared pull request in both.
- `many`: 500 pull requests in one account.
- `outage`: GitHub has a problem.
- `keychain`: the system keychain can't be read.
- `unexpected`: syncing failed for another reason.
- `unreadable`: two pull requests GitHub won't let PRism read.

## Tests

Frontend checks:

```bash
pnpm typecheck
pnpm test
```

Rust tests cover the whole workspace, including the core crate:

```bash
cargo test --manifest-path src-tauri/Cargo.toml --workspace --all-targets --no-fail-fast
```

The core crate alone:

```bash
cargo test --manifest-path src-tauri/Cargo.toml -p prism-core
```

The one test that writes to the real OS keychain is skipped by a normal run. CI runs it on macOS and Windows.

Formatting and lints, as CI runs them:

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml --all --check
cargo clippy --manifest-path src-tauri/Cargo.toml --workspace --all-targets -- -D warnings
```

## Building

```bash
pnpm tauri:build
```

The installers land under `src-tauri/target/release/bundle/`. The files for the updater are left out, because they have to be signed with the release key. For the frontend bundle alone, run `pnpm build`; it writes to `dist/`.

On macOS, Finder arranges the window of the disk image, so macOS asks the first time whether your terminal may control Finder. `CI=true pnpm tauri:build` leaves that step out, for when nobody is there to answer. The disk image then opens as a plain folder.

The logo is in `src/lib/logo.ts`. The window draws it from there, and `pnpm artwork` draws everything else that shows it: the app icons in `src-tauri/icons/`, the icon in the menu bar in `src-tauri/icons/tray/`, the pictures of the installers in `src-tauri/installer/`, and the logo by itself in `docs/design/`, as SVG for the README and as PNG for places that don't take an SVG. It also draws the small icons in the menu of that menu bar icon, from the ones the window shows. Run it after changing the logo, one of those icons, or a colour or a text in those pictures, and commit what it writes.

## Your data

A build from source uses the same database, settings and keychain entries as an installed PRism, because both use the identifier `com.zeferinix.prism` and the keychain service `com.zeferinix.prism`. They share accounts, what you've seen, done and archived, and your settings.

On macOS, the keychain asks once for every new build from source, because only the released versions are signed with a certificate from Apple. Choose **Always Allow**; after **Allow**, it asks again at the next request to GitHub.

PRism stores its database in the app data directory for `com.zeferinix.prism`, in the file `prism-v2.sqlite`:

- **macOS:** `~/Library/Application Support/com.zeferinix.prism/prism-v2.sqlite`
- **Windows:** `%APPDATA%\com.zeferinix.prism\prism-v2.sqlite` (usually `C:\Users\<you>\AppData\Roaming\com.zeferinix.prism\prism-v2.sqlite`)
- **Linux:** `$XDG_DATA_HOME/com.zeferinix.prism/prism-v2.sqlite`, or `~/.local/share/com.zeferinix.prism/prism-v2.sqlite` when `XDG_DATA_HOME` isn't set

On first start, PRism imports accounts, settings and tracked repositories from version 1's `prism.sqlite` in the same directory; the [FAQ](FAQ#what-happens-to-the-data-of-version-1) explains what is taken over.

## Signing in

On first launch choose **Sign in with GitHub**, then **Copy the code and open GitHub**, and enter the code on GitHub. Once you approve it, PRism signs in by itself. The [FAQ](FAQ#why-does-github-ask-me-to-approve-write-access) explains the access it asks for.

A build from source signs in through the same OAuth app as the released builds. If you ship builds of a fork, [register your own](Releasing#4-register-the-oauth-app).

## Development workflow

- Commit, branch and PR conventions: [CONTRIBUTING.md](https://github.com/cerinoligutom/PRism/blob/main/CONTRIBUTING.md).
- Architecture and the inbox rules: [Architecture](Architecture) and [The inbox](Inbox).
- Issues live on the [kanban board](https://github.com/users/cerinoligutom/projects/7).
- For a new contribution, pick an open issue and follow the PR template.

## Troubleshooting

PRism writes a log to `prism.log` in these folders:

- **macOS:** `~/Library/Logs/PRism/prism.log`
- **Windows:** `%LOCALAPPDATA%\PRism\Logs\prism.log` (usually `C:\Users\<you>\AppData\Local\PRism\Logs\prism.log`)
- **Linux:** `$XDG_CACHE_HOME/PRism/prism.log`, or `~/.cache/PRism/prism.log` when `XDG_CACHE_HOME` isn't set

When it's larger than 1 MB at a start, PRism renames it to `prism.old.log` and begins a new one. The log has no tokens and no text from pull requests. An error from GitHub can name an organisation, so read the lines before you paste them into an issue.

Open an issue with the bug report template if you hit something that isn't listed here.
