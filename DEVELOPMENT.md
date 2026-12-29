# Developing PRism

How to run PRism from source, test it and build it. [CONTRIBUTING.md](CONTRIBUTING.md) has the rules for commits and pull requests, and the wiki page [Architecture](docs/wiki/Architecture.md) explains how the parts fit together.

[![CI](https://github.com/cerinoligutom/PRism/actions/workflows/ci.yml/badge.svg)](https://github.com/cerinoligutom/PRism/actions/workflows/ci.yml)

## What it's made of

- [Tauri 2](https://tauri.app/): a core in Rust, and the system's own webview for the window
- Vue 3 and TypeScript, built with Vite, with Pinia, Vue Router and [VueUse](https://vueuse.org/)
- [Reka UI](https://reka-ui.com/) for how menus and dialogs behave, and Tailwind CSS
- SQLite for what PRism keeps on the computer
- The system's keychain for the sign-in: Keychain on macOS, Credential Manager on Windows, libsecret on Linux

## What you need

Everywhere:

- Rust 1.92 or later: <https://rustup.rs>
- Node 26 or later
- pnpm 12 or later: `npx get-pnpm`, or `pnpm self-update` if you already have it

Tauri needs a few things of its own. Its [prerequisites](https://tauri.app/start/prerequisites/) have the details for each system. In short:

- **macOS:** macOS 13.3 or later, and Xcode's command line tools: `xcode-select --install`
- **Windows:** Windows 10 or later, [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with "Desktop development with C++", and the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/), which Windows 11 already has
- **Linux:** WebKitGTK 2.40 or later, `gcc`, `pkg-config`, `libssl-dev`, and the packages in [Tauri's list](https://tauri.app/start/prerequisites/#linux)

## Clone and run

```bash
git clone https://github.com/cerinoligutom/PRism.git
cd PRism
pnpm install
pnpm dev          # the window in a browser, with made-up data
pnpm tauri:dev    # the real app
```

`pnpm dev` needs no Rust and no account on GitHub, so it's the quickest way to work on the interface. `pnpm tauri:dev` builds the Rust core and opens the real window. Both show a change to the interface as soon as you save it. On macOS, `pnpm tauri:dev` shows no notifications, because macOS only takes them from an app. To see them, run `pnpm tauri:build --debug --bundles app` and open the app in `src-tauri/target/debug/bundle/macos/`.

To step through the Rust code with a debugger, set `CARGO_PROFILE_DEV_DEBUG=full` first. Without it a build only knows the files and lines of PRism's own code. That's enough for a backtrace, and less than half the size.

## The window in a browser

`pnpm dev` serves the window at <http://localhost:5173>. Add `?demo=<name>` to the address to choose which made-up state it shows. The names are in `src/api/demo/scenarios.ts`:

| Name | What it shows |
| --- | --- |
| `default` | A full inbox, with every section and everything a pull request can ask |
| `empty` | An account without open pull requests |
| `quiet` | Only pull requests in "Waiting for review or checks" |
| `new` | No accounts, so the welcome page |
| `first-sync` | The first sync, with 12 of 30 pull requests loaded |
| `two-accounts` | Two accounts, with one pull request in both |
| `many` | 500 pull requests |
| `offline` | No connection at the last sync |
| `signed-out` | GitHub no longer accepts the sign-in |
| `limited` | GitHub limits the requests, with 140 of 5,000 points left |
| `outage` | GitHub has a problem |
| `keychain` | The system's keychain can't be read |
| `unexpected` | Syncing failed for another reason |
| `unreadable` | Two pull requests that GitHub won't let PRism read |

## Tests

```bash
pnpm typecheck
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml -p prism-core    # the core, in seconds
cargo test --manifest-path src-tauri/Cargo.toml --workspace      # everything in Rust
```

One test writes to the real keychain, so a normal run skips it. CI runs it on macOS and Windows.

[CONTRIBUTING.md](CONTRIBUTING.md#code-style) lists everything CI checks, with the commands to run before a pull request.

## Build

```bash
pnpm tauri:build
```

The installers are in `src-tauri/target/release/bundle/` afterwards. The files for updates are left out, because they have to be signed with the release key. For the interface alone, `pnpm build` writes to `dist/`.

On macOS, Finder arranges the window of the disk image, so macOS asks the first time whether your terminal may control Finder. `CI=true pnpm tauri:build` leaves that step out, for when nobody is there to answer. The disk image then opens as a plain folder.

[Releasing](docs/wiki/Releasing.md) describes how a version gets out, and [Platform QA](docs/wiki/Platform-QA.md) what's checked before.

## A build from source next to an installed PRism

Both use the same database, the same settings and the same entries in the keychain. So they share the accounts, what you've seen, done and archived, and everything else. [Your data](https://prism.zeferinix.com/docs/your-data#database) says where all of that is.

On macOS, the keychain asks once for every new build from source, because only the released versions are signed with a certificate from Apple. Choose **Always Allow**. After **Allow**, it asks again at the next request to GitHub.

A build from source also signs in through the same OAuth app as the released versions. If you publish builds of a fork, [register your own](docs/wiki/Releasing.md#4-register-the-oauth-app).

## The logo, the icons and the installers

The logo is in `src/lib/logo.ts`. The window draws it from there, and `pnpm artwork` draws everything else that shows it: the app icons in `src-tauri/icons/`, the icon in the menu bar in `src-tauri/icons/tray/`, the pictures of the installers in `src-tauri/installer/`, and the logo by itself in `docs/design/`, as SVG for the README and as PNG for places that don't take an SVG. It also draws the small icons in the menu of that menu bar icon, from the ones the window shows.

Run it after changing the logo, one of those icons, or a colour or a text in those pictures, and commit what it writes.

## The pictures of PRism

```bash
pnpm screenshots                 # every picture, and the social card
pnpm screenshots stats window    # only the named pictures
```

It opens the window with its made-up data in the Google Chrome on your computer, without showing it, and takes every picture twice, for a dark and for a light page. The list of pictures is in `scripts/lib/shotPictures.ts`. The clock stands still while it runs, so a picture only changes when what it shows has changed. Look at the new ones before you commit them.

- `docs/screenshots/overview-<theme>.webp` is for the README, with a coloured backdrop behind the window.
- `website/public/shots/<name>-<theme>.webp` are the website's pictures: bare cuts with no backdrop, at double resolution as WebP with quality 92. The website shows them through `SitePicture.vue`, which picks the theme. Their sizes, in CSS points, are in `website/.vitepress/shots.json`, sorted by name. The script writes that file and fails when dark and light don't come out the same size. Naming pictures runs only those; for the website pictures it changes only their entries in `shots.json`.
- `website/public/social.png` is the 1200 by 630 dark card that other sites show for a link to PRism. A full run draws it from the dark `window` cut, with the logo, "See where you're needed." in Mona Sans from `@fontsource-variable/mona-sans`, and the window cut off by the right and bottom edges. It stays below 400 KB.

`menu`, `menu-list` and `note` are in `website/public/shots/` and `shots.json` too, but a browser can't take them, so the script leaves them alone. They're the real app on macOS with made-up pull requests, at double resolution: the menu bar with the open menu, the menu by itself, and a notification. When the menu or the notifications change, take them again by hand. This repository is public, so nobody's real pull requests may be in them.

## The website

The public website lives in `website/`: a home page that shows what PRism can do, and the docs for the people who use it. It's built with VitePress 2 and a theme of our own, and published at <https://prism.zeferinix.com/>.

```bash
pnpm website:dev      # builds the demo and serves the website at http://localhost:5173
pnpm website:build    # builds the demo and the website into website/.vitepress/dist, then checks it
pnpm website:preview  # serves the built website at http://localhost:4173
```

The pages are Markdown in `website/`, with the docs in `website/docs/` and their order in `website/.vitepress/pages.ts`. The components are in `website/.vitepress/theme/`, with the home page in `home/`, the frame in `shell/`, the docs components in `docs/`, their CSS in `styles/doc.css`, and shared parts in `ui/`. The pictures are in `website/public/shots/`, with their sizes in `website/.vitepress/shots.json`.

What moves on the website is short, and nobody waits for it. The three speeds and the curve are in `styles/motion.css`, and everything takes them from there. What moves stands in `@media (prefers-reduced-motion: no-preference)`. What follows the scrolling is CSS only and also asks `@supports`, so a browser that can't do it, a printer and people who want less motion get the page as it is at the end. Whatever runs for more than five seconds needs a button that stops it, as the sparks in `home/PrismSplit.vue` have, and doesn't start without JavaScript. The docs fade from page to page, and their text stays where it is.

The website follows the system's theme until someone chooses another one in the header. The browser keeps the choice, and `setup.js` puts it on `<html>` as `data-theme` before the first paint. In the styles dark is the base, and what the light theme changes stands under `:root[data-theme="light"]`, as in the app's `tokens.css`. `systemTheme.ts` adds the same for a light system and for paper. Don't write `prefers-color-scheme` in a style: it doesn't know what someone chose, and a test looks for it. `SitePicture.vue` has both pictures, and the browser only loads the one that shows.

The text of the website has the size someone set in their browser. Nothing sets a font size on `html`, or that setting is lost, and `check-website.ts` looks for it. In the website's styles write rem for what grows with the text, and px for what doesn't, such as thin lines. Breakpoints are in rem as well: with larger text less fits next to each other, so the page gets the layout of a narrower window. The live app is the exception, because it has a text size of its own: its frame and the width it needs are in px. Below 20rem is a phone with larger text. The app's styles are in px, and the build turns them into rem here too. To see a change with larger text, choose **Very large** in Chrome under **Settings > Appearance > Font size**.

People search for words the docs don't use, such as "shortcuts" for the page **Keyboard**. A comment below a heading gives them to the search, and isn't on the page: `<!-- also: shortcuts, hotkeys -->`.

The live app on the home page is the demo that `pnpm website:demo` builds into `website/public/try/`. It takes the theme of the page around it, in `src/composables/useSystemDark.ts`. Building the website needs `gh` signed in (`gh auth login`), because it asks GitHub for the newest version; CI sets `GH_TOKEN`.

`scripts/check-website.ts` checks the built pages for dead links, missing anchors and files, files from another server, addresses that leave the site's base, pages that aren't in `DOCS`, and styles that override the browser's text size. `pnpm website:build` runs it at the end. `pnpm test` checks the links to the website from the README, the wiki and other files here, so a page or a heading that gets a new name breaks none of them unnoticed. It also compares the docs with the app, and fails when a setting, a kind of notification or a search filter isn't on its page.

The website only changes with a release. `.github/workflows/pages.yml` then builds it from the code of the version it offers to download, so the docs always describe that version, and what you merge goes online with the next one. For a correction that can't wait, see [Releasing](docs/wiki/Releasing.md#somethings-wrong-on-the-website). The workflow writes the lists that PRism reads for updates into the built site, then publishes the website and the lists together on GitHub Pages, because a deployment replaces everything that was there.

## Where to go from here

- [CLAUDE.md](CLAUDE.md) says where things go in the code, and which rules keep it reliable. It's written for coding agents and holds for everyone.
- [How PRism decides](website/docs/rules.md) and [Stats about your work](website/docs/stats.md) have the rules behind what's on screen.
- The [kanban board](https://github.com/users/cerinoligutom/projects/7) shows what's planned and in progress, and the [Roadmap](docs/wiki/Roadmap.md) what's out of scope.
