# Architecture

This page is the durable source of truth for PRism's system design. Each load-bearing decision is summarised here and linked to its ADR in `docs/adr/`.

## Top-down view

```
┌────────────────────────────────────────────────────────────────────┐
│                            PRism (desktop)                         │
│                                                                    │
│  ┌─────────────────────┐        ┌─────────────────────────────┐    │
│  │  Vue 3 frontend     │        │  Rust core (Tauri 2)        │    │
│  │  (TS / Vite / Reka  │  IPC   │  - sync worker (per acct)   │    │
│  │   UI / Tailwind /   │ <────> │  - GitHub clients           │    │
│  │   Pinia / VueUse)   │        │     - GraphQL (primary)     │    │
│  │                     │        │     - REST (fallback)       │    │
│  │  Reads from SQLite, │        │  - storage (SQLite)         │    │
│  │  renders dashboard. │        │  - keychain (GitHub tokens) │    │
│  └─────────────────────┘        │  - notifications (native)   │    │
│                                 └─────────────────────────────┘    │
│                                          │           │              │
│                                          ▼           ▼              │
│                                       SQLite      OS keychain       │
└────────────────────────────────────────────────────────────────────┘
                                          │
                                          ▼
                                  GitHub API
                            (GraphQL + REST, via HTTPS)
```

## Stack

- **Tauri 2** core (Rust + system webview) — ADR [0002](../../docs/adr/0002-stack-tauri-vue-typescript.md).
- **Vue 3 + TypeScript** frontend via Vite, with Reka UI (headless), Tailwind, Pinia, Vue Router (where multi-view), VueUse — ADR 0002.
- **SQLite** for the local cache, via `rusqlite` from the Rust core — ADR [0003](../../docs/adr/0003-local-storage-sqlite.md).
- **OS keychain** for GitHub tokens via Tauri secure storage APIs — ADR [0034](../../docs/adr/0034-sign-in-with-github-device-flow.md).
- **GraphQL-first** GitHub client, with REST only for endpoints GraphQL doesn't cover — ADR [0006](../../docs/adr/0006-graphql-first-rest-fallback.md).

## Data flow

1. **Auth.** Each account signs in to github.com through the OAuth device flow. PRism shows a code, the person approves it on GitHub, and `GET /user` identifies the account before anything is stored. The access token and refresh token go to the OS keychain; non-secret metadata (label, host, login, scopes) goes to the `accounts` table in SQLite. When GitHub rejects an access token, the client renews it and repeats the request. See ADR 0034.
2. **Sync.** A Rust worker polls per account on the configured interval (default 5 minutes, from 30 seconds up to 1 hour, or Manual to sync only on request). Each poll searches for the open PRs that involve the account, fetches the ones that changed since they were last stored, and refreshes check results, merge status and resolved threads for the rest. Then it lists the open PRs of the repositories the account tracks and does the same for those, up to 100 per poll. A PR or repository that fails is tried again in the next poll and doesn't hold up the others. Failures and rate-limit hits are isolated per account. See ADR [0004](../../docs/adr/0004-sync-polling-with-etag.md), ADR [0035](../../docs/adr/0035-sync-changed-pull-requests-individually.md) and ADR [0036](../../docs/adr/0036-list-tracked-repositories-with-graphql.md).
3. **Storage.** PRs, reviews, review threads, review comments, issue comments, timeline events, check runs, repos, and accounts live in SQLite. The cache is single-writer (sync worker) / multi-reader (UI). See ADR 0003.
4. **Status reconstruction.** "Latest status change" is not a native GitHub field. It's derived from the REST timeline events API, picking the most recent of `ready_for_review`, `convert_to_draft`, `review_requested`, `reviewed`, `merged`, `closed`, `reopened`. See ADR [0007](../../docs/adr/0007-status-timeline-from-timeline-events-api.md).
5. **Conversation depth.** Resolved-thread state requires GraphQL (`pullRequestReviewThreads.isResolved`). Conversation stats (oldest unresolved thread age, average time-to-response, resolution rate) are computed incrementally per-thread and cached, not recomputed every sync.
6. **UI.** Vue components read from SQLite on demand and re-render when the worker emits change events through Tauri's IPC. The dashboard never queries GitHub directly.

## Views

Five built-in views, switchable from the sidebar (PRD §5.2):

- **Authored by me**
- **Review requested** - open PRs waiting on your review
- **Watching** - auto-tracked involvement
- **Tracked** - every open PR in the repositories you pick in Settings -> Repositories, including the ones that don't involve you. (A dedicated GitHub-Teams-driven view was scoped but deferred; see [Roadmap](Roadmap) for the closure rationale.)
- **Archive** - PRs archived by hand or by the inactivity window below

Each view supports search, grouping (repo, org, or none), and sorting (updated, stale, or needs me, in either direction). Quick-filter chips are available everywhere except Archive (PRD §5.4).

## Auto-tracking

Any open PR that involves the user (author, assignee, commenter, or mentioned) is automatically tracked and appears in the **Watching** view (PRD §5.5).

The other open PRs of a repository only show up if you track it, and only in **Tracked**:

- PRism lists up to 200 per repository, the most recently updated first. It fetches the details of 100 per sync, so in a busy repository some rows say "not fetched yet" for a while.
- They can be read and archived like any other PR. They don't need attention or notify you unless you're mentioned or asked for a review.
- The next sync deletes one that's merged or closed, unless you archived it. Once you stop tracking the repository, it deletes all of them.

How a PR leaves the views again:

- A PR leaves the other views when it's closed or merged, and shows up in Archive after 30 days without activity (`pull_requests.updated_at` as the clock). Settings -> Sync changes the window, and 0 turns it off.
- PRism deletes closed and merged PRs 60 days after they were archived, or 60 days after they ended if auto-archive is off. Open PRs that involve you stay in Archive until you unarchive them.
- An open PR that stops involving you leaves your views, or stays in Tracked if you track its repository. PRism remembers what you'd read and archived for 60 days, in case it comes back.
- Open PRs count as stale after 7 days without activity but stay visible. The "Stale" filter chip picks them out.
- Archive is reversible (Unarchive from the Archive view); manual archive is also available from the PR row overflow menu. See ADR 0018.

## Notifications

PRism's in-app attention dots, the dock / taskbar badge, and the notifications inbox chip all derive from the same per-PR "needs me" signals, so they light and clear together. Two kinds of source feed them:

- **Conversations.** A review thread, the PR's general comment stream, or a formal review that @-mentions you needs you when someone else posts activity involving you after you last engaged with it. It clears when you reply, when the thread is resolved, or when you mark it seen. Expanding a thread, staying on the Comments or Reviews tab for about a second, and arriving from a notification all mark it seen; opening the PR doesn't. New activity re-arms it, including a reply on a resolved thread.
- **Review obligations.** You've been asked to review, or your PR has changes requested. These clear when you open the PR and re-arm on a newer request or review. The my-review-state glyph and the mergeable badge keep showing the obligation until it changes on GitHub.

Only open PRs need you. Once one is merged or closed, its dot goes out and it sends no more notifications. A conversation that's already in the inbox stays unread until you've seen it.

Native OS toasts are edge-with-re-arm (per-PR dedup). A single "Notify when a PR needs me" toggle under a master switch controls them, and both are on by default. Each toast also adds a row to the notifications inbox, where "Mark all as read" clears whatever the unread rows are about, dots included. The OS permission prompt is deferred until the first toast would fire, so users see the ask in context rather than at launch. An in-app "How signals work" page explains each signal and what triggers it.

The badge counts PRs that need you across every account. macOS shows it on the dock icon, Windows as a taskbar overlay, and Linux on desktops that listen for the Unity launcher signal.

See PRD §5.6, ADR 0017, ADR 0031, ADR 0033, and ADR 0035.

## Deep links

PRism registers the `prism://` custom URL scheme so external tools (chat messages, browser extensions, scripts, notifications fired by other apps) can deep-link into a specific PR. URL shape:

```
prism://pr/<owner>/<repo>/<number>[?host=<host>]
```

`host` defaults to `github.com`; pass a GHES host (e.g. `?host=ghes.example.com`) to target a non-github.com account. The router parses the URL, looks up the matching PR in the local cache by `(host, owner, repo, number)`, and opens the same detail surface (drawer or route, per the appearance setting) an in-app row click would. If the PR isn't tracked locally, the router falls back to opening the canonical GitHub URL via `tauri-plugin-opener` so the link still lands somewhere useful.

Implementation: `tauri-plugin-deep-link` registers the scheme; bundling emits the macOS `CFBundleURLTypes`, Linux `.desktop` `MimeType=x-scheme-handler/prism`, and Windows registry entries from `tauri.conf.json > plugins.deep-link.desktop.schemes`. The `tauri-plugin-single-instance` plugin's `deep-link` feature forwards inbound URLs into the running app on Linux + Windows so a fresh process isn't spawned for each click. Frontend handler: `src/composables/useDeepLinkRouter.ts`. Issue #339.

Out of scope for v1: `prism://search?q=...` and other non-PR routes.

## Non-functional targets

| Target | Value | Source |
|---|---|---|
| Cold start → first paint | < 2 s | PRD §8.1 |
| Render 500 PRs across 50 repos | < 500 ms | PRD §8.1 |
| Memory with 500 PRs cached | < 200 MB | PRD §8.1 |
| Binary size per platform | < 20 MB | PRD §8.1 |
| API budget per account | < 20% of 5000 req/hr | PRD §8.2 |
| 95th-percentile freshness | < 2 min stale | PRD §8.3, ADR 0004 |

## Out of scope for v1

Write actions, inline diff viewing, non-GitHub platforms, AI features, mobile/web, team analytics, custom automation, shared team views, webhook real-time updates, GitHub App auth, GitHub Enterprise Server. See [Roadmap](Roadmap) for what's deferred to post-v1.

## Decision records

See the [ADR index](https://github.com/cerinoligutom/PRism/blob/main/docs/adr/README.md) for the full list.
