<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/design/logo-dark.svg">
  <img src="docs/design/logo-light.svg" alt="PRism logo" width="120" height="120">
</picture>

# PRism

**Every PR you touch, in one quiet place. See the state, not just the noise.**

A cross-platform desktop dashboard for managing GitHub pull requests.

[![CI](https://github.com/cerinoligutom/PRism/actions/workflows/ci.yml/badge.svg)](https://github.com/cerinoligutom/PRism/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/cerinoligutom/PRism?include_prereleases&sort=semver&label=release)](https://github.com/cerinoligutom/PRism/releases/latest)
[![Licence](https://img.shields.io/github/license/cerinoligutom/PRism?label=licence)](LICENSE)
[![Platforms](https://img.shields.io/badge/platforms-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-555)](#install)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202-24C8DB)](https://tauri.app/)
[![Built with Vue](https://img.shields.io/badge/built%20with-Vue%203-4FC08D)](https://vuejs.org/)

[Install](#install) · [First launch](#first-launch) · [Development](#getting-started-development) · [Contributing](#contributing) · [Wiki](https://github.com/cerinoligutom/PRism/wiki)

</div>

---

## About

PRism gives developers, reviewers, and engineering leads a single focused dashboard for every PR they care about, across repos, orgs, and GitHub accounts, with deeper visibility into conversation state, status timelines, and review signals than GitHub's native UI provides. V1 is **read-only**: PRism observes and surfaces state; review, comment, and merge actions happen on GitHub itself.

## Status

Pre-release. The v1 features are on `main`, but nothing has been tagged yet, so the Releases page is empty. The first release is waiting on the one-time updater signing setup ([#323](https://github.com/cerinoligutom/PRism/issues/323)). Until then, [build from source](#getting-started-development).

PRism connects to github.com only. It can't sign in to GitHub Enterprise Server. See ADR [0034](docs/adr/0034-sign-in-with-github-device-flow.md).

## Stack

- [Tauri 2](https://tauri.app/) (Rust core + system webview)
- Vue 3 + TypeScript via Vite
- [Reka UI](https://reka-ui.com/) headless components + Tailwind CSS
- Pinia, Vue Router, [VueUse](https://vueuse.org/)
- SQLite (embedded) for local cache
- OS keychain for GitHub tokens (macOS Keychain / Windows Credential Manager / libsecret)

See [docs/adr/0002-stack-tauri-vue-typescript.md](docs/adr/0002-stack-tauri-vue-typescript.md) for the decision record.

## Install

Grab the installer for your OS from the [Releases page](https://github.com/cerinoligutom/PRism/releases/latest). PRism v1 ships **unsigned at the OS level** (see [ADR-0023](docs/adr/0023-release-pipeline.md)): the binaries are signed with Tauri's updater key for OTA integrity, but no Apple Developer ID and no Windows code-signing cert. Expect a one-time per-release click-through on macOS and Windows. Linux launches without a warning.

### macOS (Intel and Apple Silicon)

1. Download the matching `.dmg` from the latest release:
   - **Apple Silicon:** `PRism_X.Y.Z_aarch64.dmg`
   - **Intel:** `PRism_X.Y.Z_x64.dmg`
2. Open the `.dmg` and drag **PRism** into **Applications**.
3. First launch: right-click `PRism.app` in Applications and pick **Open**, then confirm the Gatekeeper prompt. Macs block unsigned apps when you double-click them; the right-click route is the only way through on first run.

Prefer the command line:

```bash
xattr -d com.apple.quarantine /Applications/PRism.app
```

The Gatekeeper warning recurs on the first launch after every auto-update, because macOS re-applies the quarantine attribute to the replaced bundle. Run the right-click-Open dance (or the `xattr` command) once per release.

### Windows x64

1. Download `PRism_X.Y.Z_x64_en-US.msi` from the latest release.
2. Double-click the `.msi`. Windows SmartScreen will show **"Windows protected your PC"**.
3. Click **More info**, then **Run anyway** _(screenshot: SmartScreen warning)_. The installer then walks you through the standard MSI flow.

SmartScreen recurs on the first launch after every auto-update; same **More info -> Run anyway** click-through.

### Linux x64

Pick whichever format suits your distro. Both come from the latest release page and need glibc 2.39 or newer (Ubuntu 24.04, Debian 13, Fedora 40, or later).

**AppImage** (portable):

```bash
chmod +x PRism_X.Y.Z_amd64.AppImage
./PRism_X.Y.Z_amd64.AppImage
```

**Debian / Ubuntu** (`.deb`):

```bash
sudo dpkg -i prism_X.Y.Z_amd64.deb
```

No OS-level warning on either path.

## First launch

The first time PRism opens you'll see a three-step onboarding flow.

### 1. Welcome

A short intro to what PRism does: a local, read-only dashboard that watches every PR you care about and surfaces conversation depth, reviewer status, and time-in-status across multiple GitHub accounts. Click **Connect GitHub** to move on.

### 2. Sign in with GitHub

Give the account a label if you want one (e.g. _Work_, _Personal_) and click **Sign in with GitHub**. PRism shows a short code, and **Copy code and open GitHub** takes you to the page to enter it. Once you approve PRism there, the app moves on by itself.

GitHub uses whichever account your browser is signed in to, so switch there first if you're connecting a different one.

PRism asks for:

- **`repo`** to read pull requests in private repositories. GitHub has no read-only version of it, so you'll be asked to approve write access. PRism never writes to GitHub: approve, comment and merge all open GitHub itself.
- **`read:org`** to read which teams were asked to review.
- **`offline_access`** to stay signed in without asking you again.

The sign-in is kept in the OS keychain and renews itself. You'll need to sign in again if you revoke PRism on GitHub or leave it closed for six months. **Settings -> Accounts -> Review access on GitHub** opens the page where you can check or revoke its access.

Some organisations restrict OAuth apps or use single sign-on, which can hide their private pull requests from PRism. The [FAQ](https://github.com/cerinoligutom/PRism/wiki/FAQ) covers both.

### 3. First sync

Once the account is connected, PRism kicks off the first fetch in the background and confirms when it lands. From here you can **Add another account** (loops back to step 2) or **Open PRism** to land on the dashboard.

## Where to add more accounts later

Open **Settings -> Accounts -> + Add account** to sign in to another one at any time. The dashboard unifies PRs across every connected account by default (see [ADR-0016](docs/adr/0016-unified-multi-account-dashboard.md)).

To change which orgs and repos PRism watches, go to **Settings -> Repositories** and toggle entries on or off.

## Deep links

PRism registers the `prism://` custom URL scheme on install. Open any PR PRism is tracking by clicking a link of the form `prism://pr/<owner>/<repo>/<number>` (add `?host=ghes.example.com` for non-github.com hosts). Links to PRs PRism isn't tracking fall back to opening on GitHub. See the [wiki Architecture page](https://github.com/cerinoligutom/PRism/wiki/Architecture#deep-links) for the full URL shape.

## Getting started (development)

Prerequisites and dev setup live in the wiki: [Getting Started](https://github.com/cerinoligutom/PRism/wiki/Getting-Started). The short version:

```bash
pnpm install
pnpm tauri:dev      # native window, hot reload
pnpm tauri:build    # release binary under src-tauri/target/release/bundle/
```

You need Node 26+ LTS, pnpm 12+, and Rust stable. Tauri's [Prerequisites guide](https://tauri.app/start/prerequisites/) covers the OS-specific bits.

## Project layout

```
.
├── .claude/            # Agentic-coding rules, agents, commands, skills (for Claude Code)
├── .github/            # Issue + PR templates, CODEOWNERS
├── docs/
│   ├── adr/            # Architectural Decision Records
│   ├── contracts/      # Cross-module interface specs (e.g. github-client)
│   ├── design/         # Source design tokens, prototype artboards, brand
│   └── wiki/           # Source for the GitHub wiki (mirrored)
├── src/                # Vue 3 frontend (Tauri webview)
│   ├── assets/styles/  # tokens.css, primitives.css, Tailwind entry
│   ├── components/     # AppShell, SidebarNav, StatusBar
│   ├── views/          # Dashboard, Settings, Onboarding
│   ├── stores/         # Pinia stores
│   └── router/         # Vue Router
├── src-tauri/          # Rust backend + Tauri config
├── AGENTS.md           # Instructions for non-Claude agents
├── CLAUDE.md           # Instructions for Claude Code
├── CONTRIBUTING.md     # Commit style, PR flow, ADR process
├── LICENSE
└── README.md
```

## Contributing

- Issues and roadmap: [GitHub kanban board](https://github.com/users/cerinoligutom/projects/7)
- Conventions: [CONTRIBUTING.md](CONTRIBUTING.md)
- Architectural decisions: [docs/adr/](docs/adr/)
- Long-form docs and runbooks: [wiki](https://github.com/cerinoligutom/PRism/wiki)
- Release gate: [Platform QA checklist](https://github.com/cerinoligutom/PRism/wiki/Platform-QA)

All work follows [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/); see [CONTRIBUTING.md](CONTRIBUTING.md) for the type/scope conventions used here.

## Licence

[MIT](LICENSE).
