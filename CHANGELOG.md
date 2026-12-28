# Changelog

All notable changes to PRism are documented in this file.

The format is based on [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

PRs that introduce user-facing changes append entries to the `[Unreleased]` section under the matching subheading (Added / Changed / Deprecated / Removed / Fixed / Security). Release tooling promotes `[Unreleased]` to a versioned block at release time; see `scripts/stamp-changelog.ts`.

## [Unreleased]

### Added

### Changed

### Deprecated

### Removed

### Fixed

### Security

## [2.0.0] - 2026-12-28

### Added

- The inbox. Each open pull request that involves you is in one section, which says what happens next: it needs your reply, your review or a fix, it's ready to merge, or it's someone else's turn.
- Each pull request says what it wants from you: who, in which file and line, since when, and the first words. A click opens it at that place.
- "Needs your reply", a section GitHub doesn't have. A conversation stays there until you reply, react, or someone resolves it. If it needs no answer, mark it as done. It comes back when someone writes again.
- Conflicts, failed checks, branch rules that block a merge, and pull requests that are ready to merge count as something for you to do.
- Stats, a page about your own work in the last 7 days, 30 days, 3 months or 12 months: what you merged and reviewed, how much was approved at the first try, and how long merging, the first review and your own reviews take. All of it is compared with the time before, and split up by day, repository and person.
- Every pull request has the icon of its state on GitHub, in GitHub's colours, and a label that says where it stands: draft, ready for review, in review, changes requested, conflicts, approved, ready to merge, queued, merged or closed.
- Point at an icon, a label, a bar or a face to see what it means: in the lists, in an opened pull request, on the activity page and in the stats.
- Search with words and filters such as `is:failing`, `author:ada` or `-label:dependencies`, in the inbox and in every list. A search can be saved as a view.
- The settings have a switch for each kind of event that gets a dot, a notification and a place in the number on the app icon.
- The first start takes over the accounts, settings and tracked repositories of version 1. Everything else is fetched again.
- Archiving a pull request or marking a conversation as done shows a message that names the pull request. "Undo" in it, or Cmd/Ctrl+Z, takes it back.
- `?` lists the keyboard shortcuts.
- "Open all" is on every group: the sections of the inbox, the repositories of a list, a list without groups, and the archive. The new key Shift+O does the same for the group you're in.
- The window comes back where it was, and in the same size.
- Versions to try early, such as 2.0.0-alpha.1. They offer the next one as an update, and then the release.
- An icon in the menu bar shows how many pull requests have something new. Its menu lists them, and has a line for each section that opens the pull requests in it. The icon is next to the clock on Windows, and in the top bar or panel on Linux. The settings can turn it off, and change the menu: its layout, one or two lines for each pull request, what stands at the end of a row, and how many it shows.
- PRism can open when you log in, without its window. The switch is in **Settings -> Inbox and notifications**, under **In the background**.
- A notification says when GitHub has signed an account out, because nobody may be looking at the window.
- The sections of the inbox can be dragged into another order, and each of them can be switched off: in the view options of the inbox, and in the settings.
- Text size, a setting under **Settings -> Appearance** with two sizes above the default. Icons, buttons and rows grow with the text.

### Changed

- Closing the window doesn't quit PRism any more. It goes on looking for changes and sends notifications. To quit it, choose **Quit PRism** in the menu of its icon, or press Cmd+Q on macOS. On Windows and Linux, closing the window still quits PRism when the icon is turned off or can't be seen.
- The page "How signals work" is now the guide. It goes through a row part by part, and explains every icon, label, colour, count and section. "What the icons mean" above each list has the short version.
- An opened pull request starts with its state, its threads, reviewers and checks, and its stats: how long it's been open, the wait for the first review, how fast answers come, the oldest open thread, comments, reviews and people.
- Looking at a pull request takes its dot away, but it stays in its section until it's dealt with. In version 1, opening it was enough to make a review request go away.
- The details are next to the list: first the stats and the conversations that need you, then the other threads, the discussion, reviewers, checks and the timeline.
- PRism looks for changes every minute instead of every five, and also when you come back to the window.
- A check counts by its latest run. After a push, checks have two minutes to start before the pull request counts as ready.
- The list of notifications is now the activity page, with everything that needed you, day by day.
- Lists show at a glance how far each pull request is, at every width and density: how many threads are resolved, with a bar whose tall part waits for you, the faces of the reviewers and how many approved, and how many checks passed.
- A colour means the same everywhere. Blue is a review, green is done, red is in the way, amber is under way, purple is merged, and your accent colour is what waits for you.
- PRism has a new logo: light goes into a prism and comes out in four colours. The app icon is a dark tile with rounded corners on every system, and is drawn for small sizes too, such as the title bar and the taskbar.
- On macOS, PRism is signed with a certificate from Apple, and Apple checks every version. It opens like any other app, and the keychain doesn't ask again after an update.
- The installers have PRism's look. On macOS, the window of the disk image shows where to drag the app. On Windows, both installers show PRism's picture instead of a stock one, and the setup program says what PRism does. On Linux, the software centre says it too, and GNOME Software shows PRism among the installed apps.

### Deprecated

### Removed

- The links to Unravel. Pull requests open on GitHub.
- Selecting several pull requests. With the keyboard, `e` archives one after the other.
- Installing an update when you quit. The settings install it right away.

### Fixed

- After the computer wakes up or changes networks, PRism syncs again within seconds.
- One failed request doesn't show an error any more. PRism tries again after five seconds, and says what's wrong if that fails too.
- On Linux, docks that support it show the number on the app icon.
- With a contrast theme on Windows, the icons, the labels, the bars, the switches and the current page stay visible.
- On Windows, the number on the taskbar icon is there right after a start.
- On macOS and Windows, a click on a notification opens its pull request in the notification centre too, even after PRism was quit.
- On macOS, a notification also shows a banner while PRism is still the app in front, after you closed or minimised its window.

### Security
