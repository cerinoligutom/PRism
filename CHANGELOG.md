# Changelog

All notable changes to PRism are documented in this file.

The format is based on [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

PRs that introduce user-facing changes append entries to the `[Unreleased]` section under the matching subheading (Added / Changed / Deprecated / Removed / Fixed / Security). Release tooling promotes `[Unreleased]` to a versioned block at release time; see `scripts/stamp-changelog.ts`.

## [Unreleased]

### Added

- The inbox. Each open pull request that involves you is in one section, which says what happens next: it needs your reply, your review or a fix, it's ready to merge, or it's someone else's turn.
- Each pull request says what it wants from you: who, in which file and line, since when, and the first words. A click opens it at that place.
- "Needs your reply", a section GitHub doesn't have. A conversation stays there until you reply, react, or someone resolves it. If it needs no answer, mark it as done. It comes back when someone writes again.
- Conflicts, failed checks, branch rules that block a merge, and pull requests that are ready to merge count as something for you to do.
- Search with words and filters such as `is:failing`, `author:ada` or `-label:dependencies`, in the inbox and in every list. A search can be saved as a view.
- The settings have a switch for each kind of event that gets a dot, a notification and a place in the number on the app icon.
- The first start takes over the accounts, settings and tracked repositories of version 1. Everything else is fetched again.
- Archiving a pull request or marking a conversation as done shows a message that names the pull request. "Undo" in it, or Cmd/Ctrl+Z, takes it back.
- `?` lists the keyboard shortcuts.
- "Open all" is on every group: the sections of the inbox, the repositories of a list, a list without groups, and the archive. The new keys Shift+O and Shift+U do the same for the group you're in.
- The window comes back where it was, and in the same size.

### Changed

- An opened pull request starts with its marks: how it stands, what stops it, a bar of its threads, its reviewers and its checks. They're there before the rest has loaded.
- Looking at a pull request takes its dot away, but it stays in its section until it's dealt with. In version 1, opening it was enough to make a review request go away.
- The details are next to the list: first the numbers and the conversations that need you, then the other threads, the discussion, reviewers, checks and the timeline.
- PRism looks for changes every minute instead of every five, and also when you come back to the window.
- A check counts by its latest run. After a push, checks have two minutes to start before the pull request counts as ready.
- The list of notifications is now the activity page, with everything that needed you, day by day.
- Lists show at a glance how each pull request stands, at every width and density: a mark for what stops it or that it can go, a bar for its threads whose tall part waits for you, the faces of its reviewers, and its checks.

### Deprecated

### Removed

- Selecting several pull requests. With the keyboard, `e` archives one after the other.
- The page "How signals work". Each section of the inbox explains itself next to its name.
- Installing an update when you quit. The settings install it right away.

### Fixed

- After the computer wakes up or changes networks, PRism syncs again within seconds.
- One failed request doesn't show an error any more. PRism tries again after five seconds, and says what's wrong if that fails too.
- On Linux, docks that support it show the number on the app icon.
- With a contrast theme on Windows, the marks, the bars, the switches and the current page stay visible.

### Security
