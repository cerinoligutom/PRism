# Contributing to PRism

Thanks for working on PRism. This document covers commit style, branch and pull request workflow, decisions, issues, the changelog and the wiki.

## TL;DR

- **Commits:** [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/).
- **Branches:** `<type>/<short-kebab-summary>` (e.g. `feat/inbox-saved-views`, `fix/sync-failure-banner`).
- **PRs:** open against `main`, follow the [pull request template](.github/PULL_REQUEST_TEMPLATE.md), get merged via **squash** only.
- **Decisions:** write the reason on the wiki page that describes what changed; see [Decisions](#decisions).
- **Issues:** start from one of the [issue templates](.github/ISSUE_TEMPLATE), land on the [kanban board](https://github.com/users/cerinoligutom/projects/7).

## Conventional Commits

We follow [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/). Every commit message, and crucially every **PR title** (because we squash-merge, the PR title becomes the commit message on `main`), must take the form:

```
<type>(<scope>)!: <description>

<body>

<footer>
```

### Types

| Type | Use for |
|---|---|
| `feat` | New user-visible functionality |
| `fix` | Bug fix |
| `docs` | Documentation only (README, website docs, wiki, comments) |
| `style` | Whitespace / formatting only - no logic change |
| `refactor` | Code change that doesn't alter behaviour |
| `perf` | Performance improvement |
| `test` | Tests only |
| `build` | Build system, packaging, dependency updates |
| `ci` | CI configuration |
| `chore` | Anything else (repo plumbing, housekeeping) |
| `revert` | Reverts a previous commit; body must reference the reverted SHA |

### Scopes (optional but encouraged)

`ui`, `sync`, `db`, `auth`, `tauri`, `github`, `notif`, `settings`, `docs`, `ci`, `repo`, `release`, `wiki`. Use the scope that maps to the issue label and the area of code being touched. If a change spans many areas, omit the scope. `release` is reserved for the `chore(release): vX.Y.Z` PR opened by `.github/workflows/prepare-release.yml`. `wiki` is for PRs that only touch `docs/wiki/` source.

### Breaking changes

A `!` after the type/scope marks a breaking change, and the footer must include `BREAKING CHANGE: <description>`. Example:

```
feat(tauri)!: require macOS 13.3

BREAKING CHANGE: PRism no longer starts on macOS 13.0 or 13.1.
```

### Linking issues

Reference the issue in the footer: `Closes #N`, `Fixes #N`, or `Refs #N`. A PR that closes an issue must include `Closes #N` so GitHub auto-closes it on merge.

### Examples

```
feat(ui): save a search as a view
fix(sync): keep an unreadable pull request from stopping the rest
docs(wiki): describe how a sync finds changes
chore(repo): add issue templates
build(tauri): bump tauri to 2.13.1
```

## Branch naming

`<type>/<short-kebab-summary>`. The `<type>` is the Conventional Commit type. The summary is 2-5 words. Examples: `feat/inbox-saved-views`, `fix/sync-failure-banner`, `docs/wiki-architecture`.

`main` is the only long-lived branch. Feature branches are deleted automatically on merge.

## Pull request workflow

1. Open or claim an issue. If the work is non-trivial and isn't covered by an existing issue, open one first using the appropriate template - this keeps the kanban board honest.
2. Branch from `main`.
3. Make the change. Keep PRs focused and reviewable; if a slice is growing past ~400 lines of diff, split it.
4. Open a PR. The PR title is a Conventional Commit (e.g. `feat(ui): save a search as a view`). Set the assignee and apply labels at creation time - see [PR assignees and labels](#pr-assignees-and-labels) below.
5. Fill in every section of the [PR template](.github/PULL_REQUEST_TEMPLATE.md). Empty test plans get bounced.
6. If the change makes a decision, change the pages that describe it in the same PR and give the reason in the wiki; see [Decisions](#decisions).
7. If people notice the change, update the website's docs in `website/docs/` in the same PR. They go online with the release that has the change. [CLAUDE.md](CLAUDE.md#the-docs-stay-up-to-date) lists which page belongs to which part of the app. If it adds, removes or alters an icon, label, colour, count, section or stat, or what one of them means, update the guide (`src/lib/guide.ts`) too.
8. Resolve all review threads before merging.
9. Merge via **Squash and merge**. The PR title and body become the squash commit message - no further editing needed.

`main` requires squash merges, linear history, conversation resolution, and no force pushes. Direct pushes to `main` are forbidden.

### PR assignees and labels

Every PR - whether opened by a human or an AI agent - must set its assignee and apply the right labels **at creation time**, not after. This applies to `gh pr create`, the GitHub web UI, or any agent-driven flow.

- **Assignee:** the PR opener (`--assignee @me` on the CLI).
- **`type:*` label(s):** at minimum the one matching the Conventional Commit prefix in the title. Add a second `type:*` if the PR body's "Type of change" checklist ticks more than one (for example a `ci(...)` PR that also updates `CONTRIBUTING.md` is `type:ci` + `type:docs`).
- **`scope:*` label:** if the work cleanly maps to one of the seeded scopes (`scope:ui`, `scope:sync`, `scope:db`, `scope:auth`, `scope:tauri`, `scope:github`, `scope:notif`, `scope:settings`). Cross-cutting or docs-only PRs skip the scope label.
- **`priority:*` label:** propagated from the highest-priority linked issue, if any. PRs without a priority-bearing linked issue skip this label.

Worked example: a PR titled `feat(ui): add a keyboard shortcut to mark a conversation done` that closes a `priority:p1` issue is opened with

```bash
gh pr create --assignee @me \
  --label "type:feat,scope:ui,priority:p1" \
  --title "feat(ui): add a keyboard shortcut to mark a conversation done" \
  --body "<...>"
```

Why at creation time and not after: applying labels post-create can fire project-board workflows out of order (the "Item added to project" workflow sees an unlabelled item first), and assignees drive the board's "My items" view from the moment the PR exists.

## Changelog

PRism keeps a [Keep-a-Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/) file at [`CHANGELOG.md`](CHANGELOG.md). If your PR introduces a user-facing change (new functionality, a behaviour change, a bug fix worth surfacing, a deprecation, a removed surface, or a security-relevant fix), append a one-line bullet to the matching subheading under `[Unreleased]` in the same PR. Internal refactors, build / CI plumbing, and docs-only changes don't need an entry. Releases promote `[Unreleased]` to a dated version block via `pnpm stamp-changelog --version X.Y.Z`; don't add dated version headings by hand.

## Decisions

There are no decision records. When a decision changes how PRism works, change the pages that describe it in the same pull request. The wiki says how PRism is built, so give the reason there in a sentence or two. The website says what people notice. When the reason only matters for one piece of code, put it in a comment next to that code.

## Wiki

The wiki is for people who work on PRism. How to use PRism is on [the website](https://prism.zeferinix.com/), and only there; [DEVELOPMENT.md](DEVELOPMENT.md#the-website) says how to change it.

Authoritative wiki source lives in [`docs/wiki/`](docs/wiki/) so changes go through PR review. The published wiki at <https://github.com/cerinoligutom/PRism/wiki> is **mirrored automatically** by [`.github/workflows/wiki-sync.yml`](.github/workflows/wiki-sync.yml) on every push to `main` that touches `docs/wiki/`. The workflow can also be triggered manually from the Actions tab (`workflow_dispatch`).

Don't edit the published wiki directly - the next sync overwrites it. Edit `docs/wiki/`, open a PR, and the sync runs on merge.

### One-time setup

The workflow needs two prerequisites; they only have to be done once.

1. **Initialise the wiki repo.** GitHub doesn't create the wiki's underlying git repo until a first page exists. Visit <https://github.com/cerinoligutom/PRism/wiki> and create any placeholder page through the UI - the next sync overwrites it.
2. **Create the `WIKI_TOKEN` secret.** Generate a fine-grained PAT at <https://github.com/settings/personal-access-tokens/new> scoped only to this repository, with **Repository permissions -> Contents: Read and write**. Set an expiry that fits your rotation cadence. Add it as a repo secret named `WIKI_TOKEN` at <https://github.com/cerinoligutom/PRism/settings/secrets/actions>.

### Wiki page names

GitHub turns hyphens into spaces, so `Platform-QA.md` becomes the page **Platform QA**.

### Manual fallback

If the workflow is offline (token expired, wiki repo wedged), a one-shot manual sync still works:

```bash
SHA=$(git rev-parse --short HEAD)
git clone git@github.com:cerinoligutom/PRism.wiki.git /tmp/PRism.wiki
rsync -av --delete --exclude='.git' docs/wiki/ /tmp/PRism.wiki/
cd /tmp/PRism.wiki
git add -A
git commit -m "sync from docs/wiki@${SHA}"
git push
```

## Issues

- Pick the template that fits: bug, feature request, or chore.
- Add a `type:*` label and a `scope:*` label.
- Assign a milestone if one fits.
- After creating, drop the issue onto the [kanban board](https://github.com/users/cerinoligutom/projects/7).

## Code style

CI checks these on every PR; run them before opening one.

Frontend:

```bash
pnpm check-version
pnpm typecheck
pnpm test
pnpm build
pnpm website:build
```

`pnpm website:build` asks GitHub for the newest release through `gh`, so sign in with `gh auth login` first.

Rust, for the whole workspace including `prism-core`:

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml --all --check
cargo clippy --manifest-path src-tauri/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --workspace --all-targets --no-fail-fast
```

CI skips the Rust part when a PR changes nothing that Rust reads, such as a page of the website. [`scripts/rust-affected.sh`](scripts/rust-affected.sh) decides that. On `main` everything runs every time.

CI also checks that the PR title is a Conventional Commit and scans for secrets with gitleaks. On macOS and Windows it runs the one test that writes to the system keychain.

- **Rust:** `rustfmt` defaults; `clippy` warnings treated as errors.
- **TypeScript:** `strict: true`, no `any`.
- **Markdown:** plain ASCII with straight quotes and single hyphens; no em or en dashes, no smart quotes, and don't split sentences across lines.

## Communication

- Architecture: [Architecture](https://github.com/cerinoligutom/PRism/wiki/Architecture).
- Running PRism from source: [DEVELOPMENT.md](DEVELOPMENT.md).
- Using PRism: [the website](https://prism.zeferinix.com/).
- Roadmap and planning: the [kanban board](https://github.com/users/cerinoligutom/projects/7) and issues.
- Bugs and feature ideas: GitHub issues.
