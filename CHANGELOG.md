# Changelog

All notable changes to PRism are documented in this file.

The format is based on [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

PRs that introduce user-facing changes append entries to the `[Unreleased]` section under the matching subheading (Added / Changed / Deprecated / Removed / Fixed / Security). Release tooling promotes `[Unreleased]` to a versioned block at release time; see `scripts/stamp-changelog.ts`.

## [Unreleased]

### Added

- Auto-update toggle in Settings, opt-in by default (#308).
- In-app "What's new" dialog (#305).
- `E` keyboard shortcut to archive (or unarchive on the Archive view) the focused PR row; arrow keys move the focus highlight through the list (#332).
- Bulk multi-select on dashboard rows with an inline checkbox; the toolbar above the list archives every selected PR in one batched write per account, with Shift+click for range extension (#331).
- Configurable auto-archive window in Settings -> Sync; defaults to 30 days, 0 disables auto-archive, capped at 365 (#333).
- App icon badge on Windows (taskbar overlay) and Linux (desktops that listen for the Unity launcher D-Bus signal), showing the same count as the macOS dock badge (#330).
- `prism://` custom URL scheme for deep-linking into a specific PR; URL shape `prism://pr/<owner>/<repo>/<number>` with an optional `?host=` query for non-github.com PRs, falling back to opening on GitHub when PRism isn't tracking the PR (#339).
- Hover tooltip on the `PRismAvatarStack` overflow pill listing the hidden logins, with one-line / per-line / "...and N more" formatting based on count (#341).
- "Every 30 minutes", "Every hour", and "Manual" options in Settings -> Sync; Manual (sentinel `sync_interval_seconds = 0`) parks the scheduler so only `Cmd+R` and the Refresh button trigger a cycle, and the status bar shows "On demand" with no "Next in" countdown (#358).
- Dashboard PR row time cell now self-updates every minute (no more frozen "56s ago"), shows a combined tooltip explaining the last-updated timestamp + the status label, and colour-codes the status chip (green for approved, red for failing / changes / conflicts, yellow for stale). Reviewer summary numbers right-align to the column edge instead of hugging a variable-width avatar stack (#362).
- "Open on Unravel" button on each PR row, beside "Open on GitHub". Opens `https://www.unravel.sh/{owner}/{repo}/pull/{number}` externally via `tauri-plugin-opener` (#368).
- Conversation stats sidebar (oldest unresolved, avg response, resolution rate, comments, participants, reviews submitted, last activity) is now visible on every PR detail tab in both drawer and detail-route modes; a new "Comments" tab renders the PR-level issue comments via the existing markdown pipeline (#408).
- "View changelog" button in Settings -> About opens the full changelog at any time, including unreleased changes (#375, #377).
- Notifications inbox in the sidebar. Every desktop notification also lands there, with read / unread state and an unread count on the sidebar entry. Settings -> Notifications sets how many to keep (500 by default) (#378, #379, #380).
- The first sync shows how many pull requests it has fetched so far, and the last onboarding step now ends with "Go to dashboard" (#388).
- Sort direction toggle, plus "select all" and "Open all" (in GitHub or Unravel) on each group header. Selected rows stay selected when you switch views (#420).
- "Open on Unravel" and "Open on GitHub" buttons in the header of the PR drawer and detail page (#424).
- One attention dot on each PR row for anything that needs you, next to an icon for your own review state: author, review requested, changes requested, approved, or commented (#435, #456).
- "How signals work" page in the sidebar, explaining each dot, icon, and count, and what clears it (#436).
- Clicking a notification about a review thread, on the desktop or in the inbox, opens the PR at that thread (#437).
- "Mark seen" on each thread, and "Mark all seen" on the Comments and Reviews tabs. Expanding a thread, staying on either tab for about a second, or arriving from a notification does the same (#437, #456).
- Notifications when your review is requested, when changes are requested on your PR (#450), and when a review @-mentions you (#456).
- Tracked lists every open PR in the repositories you track, including the ones that don't involve you, up to 200 per repository. You can read and archive them like any other PR, they don't notify you, and they go when they're merged or closed. Lists with hundreds of PRs open as quickly as short ones (#489).

### Changed

- Backend logs now flow through the `tracing` crate; default level is `warn` and `RUST_LOG` overrides apply (#334).
- Multi-account dashboard rows show the union of involved threads across every tracked account; a thread visible to two accounts counts once and the threads-bar matches the unified view's account scope (#338).
- Status timeline tab now renders the wider GitHub event set per ADR-0027: label add/remove, assignee add/remove, milestone add/remove, force-pushes, base-branch changes, and lock/unlock (#342).
- Renamed the "Assigned to me" sidebar entry and view title to "Review requested" so the label matches the underlying `is_review_requested` predicate (and doesn't get confused with GitHub's `assignees` array); route slug is now `/dashboard/review-requested`. Every view also gained a one-line subtitle explaining what's inside (#366).
- Threads, Reviews, and Comments tabs in the PR detail view now share a consistent bordered + filled card chrome with an accent-colour border on hover, and the comment / review body and author lines step up one token to the 14px design-system body size for more comfortable reading. The conversation stats sidebar also gets its own scroll body so it stays visible while the active tab scrolls under it. The state-badge tooltip on each thread now renders the same INVOLVED / OUTDATED chip pills used inline, and the Threads tab header gains an info button explaining the badge colours and chip meanings. The ThreadsBar segment and breakdown tooltips swap their plain text / colour-dot rendering for the same icon + badge swatch used in the conversation legend so the visual identity carries across the dashboard row and the PR detail surfaces. The dashboard toolbar gains a matching info button whose popover explains the attention dot, your review state icons, and the thread badges in one place (#413, #435).
- Application bundle identifier changed from `com.cerinoligutom.prism` to `com.zeferinix.prism` ahead of v1 distribution. Clean cutover, no migration: the first launch under the new id starts fresh on onboarding, so pilot users must re-add their GitHub accounts. The previous install's per-id state is orphaned rather than deleted; remove it manually if desired. On macOS that is `~/Library/Application Support/com.cerinoligutom.prism/`, `~/Library/Caches/com.cerinoligutom.prism/`, `~/Library/WebKit/com.cerinoligutom.prism/`, and the Keychain entries under service `com.cerinoligutom.prism` (#384).
- Legends open on click instead of hover, stay open until you dismiss them, and include a colour key. PRs without review threads show `0/0` instead of a dash, and reviewer counts read approved / commented / changes requested (#424).
- The status bar and the sync activity panel describe the same step in the same words, and a rejected token reads "Sign in again" (#394).
- The app icon badge counts PRs that need you instead of unread PRs (#432).
- A single "Notify when a PR needs me" toggle replaces the separate attention and mention toggles (#435).
- Opening a PR no longer clears its conversations. They stay lit until you reply, the thread is resolved, or you mark them seen. Review requests and requested changes do clear when you open the PR, and light up again on a newer one (#428, #456).
- Filter chips, "Archive selected", and the `E` shortcut keep working while PRism syncs (#489).
- "Open all" asks first when it would open more than 15 tabs (#489).
- Connect accounts with "Sign in with GitHub" instead of a Personal Access Token. PRism shows a short code to enter on GitHub, then keeps itself signed in. Accounts you added with a token keep working until GitHub rejects it, and signing in again keeps their read and archive state (#476).
- Building from source now needs Node 26 and pnpm 12 or later, and Linux builds need glibc 2.39 or later (#478).

### Deprecated

### Removed

- Adding an account with a Personal Access Token, and adding GitHub Enterprise Server hosts, which were never tested. PRism signs in to github.com only (#476).

### Fixed

- Conversation drawer / route refreshes in place when a sync cycle completes; cached entries for non-visible PRs drop so the next open re-hydrates (#337).
- Dashboard "Refresh now" / "Try again" buttons trigger a sync cycle instead of re-running the local DB query, matching the `Cmd/Ctrl+R` keyboard binding (#356).
- Dashboard PR row polish: time column drops the hour remainder past a week (so "120d" no longer wraps), reviewer-stack tooltip hit area matches the visible avatars, and the reviewer summary numbers share a single vertical baseline (#360).
- Group header "active X ago" reflects the latest activity in the group (matches the freshest row and updates when the group filter flips between repo / org / none) and shows a single combined tooltip instead of two stacked chips (#364).
- Clicking a row in the Notifications inbox now opens the PR in drawer mode as well as route mode; the handler navigates to the matching dashboard view before expanding the drawer so the host is mounted (#400).
- A deleted repository, or an organisation that blocks PRism, no longer stops the rest of the account from syncing (#476).
- Clicking a desktop OS notification now honours the active detail surface (drawer mode opens the drawer; route mode opens the detail route, unchanged). The desktop, deep-link, and inbox click paths now share one routing helper so future surface changes only need one edit (#410).
- Sync cycle now surfaces a warn-level activity row + tracing log when the PR-detail GraphQL response resolves `repository.pullRequest` to null, carrying the PR coordinates and a 256-byte body excerpt so the silent miss (which leaves detail-derived columns and the conversation tables empty) is diagnosable without enabling `RUST_LOG` (#402).
- Removing an account now also purges the `etags` rows the sync worker stamped under that account's key prefix; the accounts DELETE alone left every cached REST + GraphQL entry on disk because `etags` has no foreign key on `accounts` (#405).
- Sync cycle no longer stamps the pre-flight, post-flight body-hash, or repair cache markers for a PR when the detail GraphQL response resolves `repository.pullRequest` to null; previously all three were written regardless, locking the empty state in so future cycles skipped the fetch and the conversation tables stayed empty forever. The next cycle now retries on the normal path until discovery prunes the relation or GitHub returns the full payload (#403).
- Remove works again on the Accounts panel, now behind a confirmation dialog, and "+ Add account" sits below the account list (#386).
- Sidebar counts keep updating after a sync while you're on Settings, Notifications, or onboarding (#390).
- PRs no longer go missing from "Authored by me" and "Review requested" when GitHub's search response hasn't changed since the last sync (#396).
- PRs that wrongly showed no reviewers fill in on a later sync (#397).
- Thread counts, mentions, and the attention dot refresh on every sync, not only after you open the PR (#422).
- Using the same login on github.com and an Enterprise host no longer flags one host's PRs as needing you on the other (#430).
- The attention toggle in Settings -> Notifications now takes effect; it was ignored before (#430).
- The attention dot, app icon badge, inbox, and sidebar count update as soon as you open a PR or mark something seen, instead of on the next sync (#437, #449, #456).
- Settings -> Accounts warns about a token GitHub rejected while the panel was closed, keeps the account marked after you dismiss the banner, and clears the warning once the account syncs again (#470).
- The rejected account's card in Settings -> Accounts is readable in the light theme (#470).
- The Windows taskbar badge shows "99+" from 100 PRs up instead of "9+" (#470).
- Settings -> Notifications no longer says the app icon badge is macOS-only (#470).
- A middle-click on a link in a comment, and "Open Link" in its right-click menu, open your browser. They used to load the page in PRism's own window. Links such as `../blob/main/README.md` open as well; they did nothing before (#522).
- Screen readers announce the dashboard's refresh button by name (#470).
- PRs from repositories you loaded in Settings -> Repositories show up. Before, they could make every sync fail or stay hidden (#480).
- Merged and closed PRs leave Tracked, stop asking for your attention, and move to Archive after the period set in Settings -> Sync. Before, PRism kept them as open (#481).
- A PR that GitHub's search leaves out for a while keeps what you've read and archived, and doesn't notify you about the same things again (#481).
- Notifications you've dealt with stay read when PRism deletes their PR (#481).
- "Mark seen" also works on merged and closed PRs (#481).
- CI results, merge conflicts, and resolved threads update on the next sync, without waiting for a push or a comment (#482, #490).
- A PR that fails to load no longer stops the rest of the sync. The sync activity panel names it, and the next sync tries again (#483).
- A long error message with accented characters in it no longer crashes PRism (#483).
- Comments, reviews, and CI results no longer go missing when a request fails partway through a sync (#484).
- A PR leaves "Review requested" once your review isn't needed any more, even if you're still involved in it (#485).
- Mentions posted while a sync is running are noticed, and so are mentions in bold, italics, or tables, and in reviews that took a while to write (#486).
- Two accounts that share a repository both sync it and list its PRs, and removing one of them keeps the other's (#487).
- A thread stays unread until each of your accounts that it concerns has seen it, and a notification opens the PR as the account it was for (#487).
- Open PRs that you archive stay in Archive. Before, PRism deleted them after 60 days (#488).
- Reviewers still show as approved or changes requested after they reply in a thread, and reviews after the first 30 no longer go missing (#492).
- When another review requests changes after you've opened your PR, you're notified again (#492).
- Replies, mentions, and requested changes that PRism hasn't synced yet no longer count as seen when you look at the PR (#494).
- You're notified when someone asks for your review again shortly after you've reviewed, even if PRism didn't sync in between (#495).
- Your login inside code, or in a package name such as `@you/tools`, no longer counts as a mention (#496).
- The Timeline tab of a PR with more than 500 events includes the newest ones, and they count when the list is sorted (#497).
- Removing an account while it syncs no longer leaves "Sync failed" in the status bar (#498).
- Picking another interval in Settings -> Sync applies right away. After Manual, PRism didn't sync by itself again until you refreshed (#500).
- Code in diffs and comments is highlighted in packaged builds, not only in development (#503).
- Pull request titles are readable at every window size. At the default size they had room for two or three words, and in a narrow window there was no title at all. The other columns now get narrower with the list. The density switch is no longer cut off, and the example row on "How signals work" shows its title (#504).
- Enter opens the pull request that the arrow keys highlighted. It used to open the one you had clicked last, or nothing. The arrow keys skip the rows of collapsed groups, so `E` no longer archives a pull request that is not on screen. Pressing `E` in a row's menu does nothing to the list behind it (#505).
- An open pull request keeps its title, its links and its timeline when it leaves the list behind it, for example because it was merged (#506).
- "Mark all as read" in the inbox lasts. It used to clear the markers until the next refresh, because it only saved something for notifications whose pull request was already deleted. It now marks what the notifications are about as seen, so the attention dots and the badge go out as well (#507).
- Switching to PRism no longer opens a pull request that a notification was about. Only clicking the notification does, and that works however old it is. On Windows it has to be on screen still (#508).
- One press of Escape closes the pull request that you opened. The first press used to close a tooltip (#509).
- Enter and Space on a button inside a notification or a review thread use that button. They used to open the notification, or to expand the thread. Tab stops at each of these buttons once instead of twice (#510).
- The highlight in the sidebar goes away as soon as nothing in that view needs you any more, for example after you archive or open a pull request. It used to wait for the next sync (#511).
- A second click on the sync status closes its panel (#512).
- Filters and the search no longer stay on when you go to another view by way of Settings or the inbox. An empty Archive said "No PRs match these filters", and had no way to turn them off (#513).
- An empty inbox shows a notification that arrives while you have it open (#515).
- Nothing covers a group's header any more while you scroll. The reviewers' avatars went over it, and so did the bar that appears when you select something (#514).
- When "Install now" in the update banner fails, the banner says why. In Settings, the last error goes away when you check or install again (#516).
- A notification about a comment or a review opens the pull request on that tab, and stays read. It used to open the Threads tab, and turned unread again. A click on a desktop notification also works for the pull request you already have open (#517).
- Times in cards are small, faint and at the right edge, as they were designed to be, and the time of a stale pull request is amber. Their styles never applied (#518).
- Long names no longer run into the text next to them, or leave it no room. A branch name now gives way before the author's name does, and a repository's name before it covers the status of its group. In a small window, an open pull request shows its statistics below the conversation, and the choices in Settings -> Appearance sit below their labels (#519).
- The code above a review thread scrolls sideways as a whole. Each long line used to scroll on its own, out of step with the lines around it, and the first line was cut off (#520).

### Security

- Updated the TLS, HTTP, JSON, SQLite, and HTML-sanitising libraries, along with the other Rust and npm dependencies, to versions with no known vulnerabilities. Building from source now needs Rust 1.92 or later (#464).
