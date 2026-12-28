# AGENTS.md - Instructions for AI coding agents

The full ruleset is in [CLAUDE.md](CLAUDE.md), and it applies to every agent. This page is the short version.

## Read first

1. [README.md](README.md) - what PRism is and what it's for.
2. [CLAUDE.md](CLAUDE.md) - where things go, the working agreements, style and quality bar.
3. [DEVELOPMENT.md](DEVELOPMENT.md) - how to run, test and build PRism.
4. [docs/wiki/Architecture.md](docs/wiki/Architecture.md) - how the parts fit together.
5. [website/docs/rules.md](website/docs/rules.md) - the rules for what needs you, if you touch any of it.
6. [CONTRIBUTING.md](CONTRIBUTING.md) - commits, branches, pull requests and releases.

## Non-negotiables

- **`derive` is the only place that decides what needs you.** Everything else reads its result.
- **PRism never writes to GitHub.**
- **Never commit secrets, or real data from someone's GitHub account.** Tokens live in the OS keychain and nowhere else. Test data is made up.
- **Conventional Commits** on every commit and PR title. PRs are squash-merged, so the PR title becomes the commit on `main`.
- **A change that people notice updates the website's docs** in the same PR. [CLAUDE.md](CLAUDE.md#the-docs-stay-up-to-date) lists which page belongs to which part of the app.
- **Link to a GitHub issue** in every PR - `Closes #N` or `Refs #N`.
- **Set the PR's assignee and labels when you create it.** See [CONTRIBUTING.md](CONTRIBUTING.md#pr-assignees-and-labels).
- **Australian English** in prose, comments, and identifiers.
- **Plain formatting**: no smart quotes, no em-dashes, no en-dashes.
- **Don't invent files.** Update existing docs; only create new markdown when the new document is itself the deliverable.

## Before you say it's done

- `pnpm typecheck`, `pnpm test` and `pnpm build` pass.
- `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` pass for the whole workspace. The commands are in [CLAUDE.md](CLAUDE.md#commands).
- New code has tests where the change is non-trivial.
- You've read your own diff once more.

## When in doubt

Ask. Don't guess at architecture and don't ship placeholder code.
