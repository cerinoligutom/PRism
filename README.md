<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/design/logo-dark.svg">
  <img src="docs/design/logo-light.svg" alt="PRism logo" width="120" height="120">
</picture>

# PRism

**Every PR you touch, in one quiet place. See the state, not just the noise.**

A cross-platform desktop dashboard for managing GitHub pull requests.

[The website](https://prism.zeferinix.com/) shows what PRism can do and how to use it.

[![CI](https://github.com/cerinoligutom/PRism/actions/workflows/ci.yml/badge.svg)](https://github.com/cerinoligutom/PRism/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/cerinoligutom/PRism?include_prereleases&sort=semver&label=release)](https://github.com/cerinoligutom/PRism/releases)
[![Licence](https://img.shields.io/github/license/cerinoligutom/PRism?label=licence)](LICENSE)
[![Platforms](https://img.shields.io/badge/platforms-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-555)](#install)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202-24C8DB)](https://tauri.app/)
[![Built with Vue](https://img.shields.io/badge/built%20with-Vue%203-4FC08D)](https://vuejs.org/)

[Install](#install) - [First launch](#first-launch) - [Development](#development) - [Contributing](#contributing) - [Wiki](https://github.com/cerinoligutom/PRism/wiki)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/overview-dark.webp">
  <img src="docs/screenshots/overview-light.webp" alt="PRism's inbox. Pull requests are grouped by what they need from you, each with who asked, where and since when. The selected one is open next to the list, with its numbers and the conversations that need an answer.">
</picture>

---

## What it does

PRism shows every open pull request that involves you, across repositories, organisations and accounts. They're sorted by what happens next, like in GitHub's own inbox: what needs your reply, your review or a fix, what's ready to merge, and what waits for someone else.

Each one also says what GitHub leaves out:

- **Where you're needed.** Who is waiting for you, in which file and line, since when, and what they wrote.
- **The conversation.** The threads that wait for you, in full and with the code they're about, next to the list.
- **How it's going.** Its state, reviewers and checks, open and resolved threads, how long it waited for a review, and how fast answers come.
- **How you're doing.** What you merged and reviewed in the last week, month, quarter or year, how long it took, and how that compares with the time before.
- **In the background.** Closing the window doesn't quit PRism. It goes on looking for changes and sends notifications, and an icon in the menu bar shows how many pull requests have something new and lists them. PRism can also open when you log in.

Point at an icon to see what it means. The guide in the app explains every icon, label and colour.

PRism only reads. Commenting, reviewing and merging happen on GitHub, one click away.

## Status

Version 2 is in alpha. The [Releases page](https://github.com/cerinoligutom/PRism/releases) has the newest one at the top, with installers for macOS, Windows and Linux.

PRism works with github.com only. GitHub Enterprise Server isn't supported.

## Stack

- [Tauri 2](https://tauri.app/) (Rust core + system webview)
- Vue 3 + TypeScript via Vite
- [Reka UI](https://reka-ui.com/) headless components + Tailwind CSS
- Pinia, Vue Router, [VueUse](https://vueuse.org/)
- SQLite (embedded) for local cache
- OS keychain for GitHub tokens (macOS Keychain / Windows Credential Manager / libsecret)

## Install

Grab the installer for your OS from the [Releases page](https://github.com/cerinoligutom/PRism/releases). The newest version is at the top, and its files are under **Assets**. On macOS, PRism is signed with an Apple Developer ID and checked by Apple. It isn't signed for Windows, so Windows warns you when you open the installer. Linux launches without a warning.

You only need that page once. PRism updates itself, and keeps the kind of installation you picked: **Settings -> About and updates -> Check now**.

### macOS (Intel and Apple silicon)

PRism needs macOS 13.3 or later.

1. Download the `.dmg` for your Mac:
   - **Apple silicon:** `PRism_X.Y.Z_aarch64.dmg`
   - **Intel:** `PRism_X.Y.Z_x64.dmg`
2. Open the `.dmg` and drag **PRism** into **Applications**.
3. Open PRism. macOS says that it was downloaded from the Internet, and that Apple found no malicious software in it. Choose **Open**.

macOS doesn't ask again after an update that PRism installs.

### Windows x64

PRism needs Windows 10 or later.

1. Download one of the two installers:
   - **For you alone:** `PRism_X.Y.Z_x64-setup.exe`. It doesn't need an administrator.
   - **For everyone on the computer:** `PRism_X.Y.Z_x64_en-US.msi`.
2. Double-click it. Windows SmartScreen shows **"Windows protected your PC"**.
3. Click **More info**, then **Run anyway**, and follow the installer.

SmartScreen asks again for each version you download.

### Linux x64

Pick whichever format suits your distro. All of them need glibc 2.39 or newer (Ubuntu 24.04, Debian 13, Fedora 40, or later).

**AppImage** (portable):

```bash
chmod +x PRism_X.Y.Z_amd64.AppImage
./PRism_X.Y.Z_amd64.AppImage
```

**Debian / Ubuntu** (`.deb`):

```bash
sudo apt install ./PRism_X.Y.Z_amd64.deb
```

You can also open the file in Ubuntu's App Center. It calls the package "Potentially unsafe", as it does with every package from outside its store.

To remove it, use its package name: `sudo apt remove p-rism`.

**Fedora and others** (`.rpm`):

```bash
sudo dnf install ./PRism-X.Y.Z-1.x86_64.rpm
```

`dnf` warns that it skipped its OpenPGP check, because PRism's package has no such signature.

## First launch

On first open, PRism shows a welcome page with **Sign in with GitHub**. PRism then shows a short code; **Copy the code and open GitHub** copies it and opens the page where you enter it. Once you approve PRism there, the app signs you in by itself.

GitHub uses whichever account your browser is signed in to, so switch there first if you're connecting a different one. If the code expires before you approve it, start again to get a new one.

PRism asks for:

- **`repo`** to read pull requests in private repositories. GitHub has no read-only version of it, so you'll be asked to approve write access. PRism never writes to GitHub: commenting, reviewing and merging happen on GitHub.
- **`read:org`** to read which teams were asked to review.
- **`offline_access`** to stay signed in without asking you again.

The sign-in is kept in the OS keychain and renews itself. You'll need to sign in again if you revoke PRism on GitHub or leave it closed for six months. **Settings -> Accounts -> Review access on GitHub** opens the page where you can check or revoke its access.

Some organisations restrict OAuth apps or use single sign-on, which can hide their private pull requests from PRism. [Missing pull requests](https://prism.zeferinix.com/docs/missing-pull-requests) covers both.

## Where to add more accounts later

Open **Settings -> Accounts -> Add an account** to sign in to another one at any time. PRism shows the pull requests of all accounts together; pick one in the sidebar to see only its own.

To change which repositories PRism tracks, go to **Settings -> Repositories** and switch entries on or off.

## Deep links

PRism registers the `prism://` custom URL scheme on install. A link of the form `prism://pr/<owner>/<repo>/<number>` opens the pull request in PRism, or on GitHub if PRism doesn't have it. The [Architecture](https://github.com/cerinoligutom/PRism/wiki/Architecture#links) page has the URL shape.

## Development

```bash
pnpm install
pnpm dev            # the window in a browser, with made-up data
pnpm tauri:dev      # the real app
pnpm tauri:build    # an installer for your system
```

[DEVELOPMENT.md](DEVELOPMENT.md) has the prerequisites, the tests and the rest of the setup.

## Contributing

- Issues and roadmap: [GitHub kanban board](https://github.com/users/cerinoligutom/projects/7)
- Conventions: [CONTRIBUTING.md](CONTRIBUTING.md)
- How PRism is built, and the runbooks: [wiki](https://github.com/cerinoligutom/PRism/wiki)
- Release gate: [Platform QA checklist](https://github.com/cerinoligutom/PRism/wiki/Platform-QA)

All work follows [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/); see [CONTRIBUTING.md](CONTRIBUTING.md) for the type and scope conventions used here.

## Licence

[MIT](LICENSE).
