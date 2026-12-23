# Roadmap

PRism v1 is delivered across seven milestones. Each milestone is tracked in GitHub; the kanban board view of all milestones is at <https://github.com/users/cerinoligutom/projects/7>.

| Milestone | Focus |
|---|---|
| [M1 — Foundations](https://github.com/cerinoligutom/PRism/milestone/1) | Tauri scaffold, PAT auth + keychain storage, SQLite schema, single-account GitHub sync (REST + GraphQL clients) |
| [M2 — Core dashboard](https://github.com/cerinoligutom/PRism/milestone/2) | Four views (authored / reviewer / watching / tracked), grouping by org and repo, basic per-PR row (title, timing, reviewer state, CI summary) |
| [M3 — Conversation depth](https://github.com/cerinoligutom/PRism/milestone/3) | Per-thread state, comment-type breakdown, conversation stats (oldest unresolved, avg time-to-response, resolution rate), per-thread previews |
| [M4 — Triage UX](https://github.com/cerinoligutom/PRism/milestone/4) | Sorting, quick-filter chips, search, unread/mention highlighting, "needs my attention" composite signal |
| [M5 — Multi-account & GHE](https://github.com/cerinoligutom/PRism/milestone/5) | Multiple PATs, per-account host config, GHE compatibility testing |
| [M6 — Notifications & polish](https://github.com/cerinoligutom/PRism/milestone/6) | Desktop notifications, in-app badges, settings UI, last-synced indicator, manual refresh, archive bucket, TTL |
| [M7 — Hardening & launch](https://github.com/cerinoligutom/PRism/milestone/7) | Performance tuning, rate-limit guardrails, error handling, keychain edge cases, cross-platform QA (see [Platform QA](Platform-QA)). Also picks up the cosmetic Team -> Tracked rename (#220) since the current "Team" view is per-repo opt-in, not GitHub-Teams-driven, and replaces the PATs from M1 and M5 with GitHub sign-in ([#476](https://github.com/cerinoligutom/PRism/issues/476)) |

Milestone order is indicative; M1 must land first, but the others overlap.

A dedicated GitHub-Teams-driven view (originally scoped as M8) was deferred during pre-v1 review. Tier 1 (`team-review-requested:org/slug` filter only) returns nothing for orgs that use custom label-fanout review automation - common for any non-trivial review routing - because those workflows request individual users, not teams. Tier 2 (team-member match against `requested_reviewers` and `pull_requests.author_login`) requires per-team-repo enumeration to surface PRs from teams the viewer isn't on, at a material ongoing core-budget cost. The Tracked view (M7) plus org grouping covers the practical team-lead workflow without team plumbing. See milestone [#9](https://github.com/cerinoligutom/PRism/milestone/9) for the full closure rationale; reopen if usage signals warrant.

## Pre-v1 polish

Items carried over from M3-M6 that were cleared before v1.0.0. These shipped:

- **Notifications** - Windows taskbar overlay and Linux launcher badges ([#330](https://github.com/cerinoligutom/PRism/issues/330)).
- **Archive** - bulk archive ([#331](https://github.com/cerinoligutom/PRism/issues/331)), the `E` keyboard shortcut ([#332](https://github.com/cerinoligutom/PRism/issues/332)), and a configurable auto-archive window ([#333](https://github.com/cerinoligutom/PRism/issues/333)).
- **Developer experience** - `tracing` instead of `eprintln!` ([#334](https://github.com/cerinoligutom/PRism/issues/334)), and `src-tauri/src/sync/worker.rs` split into modules ([#335](https://github.com/cerinoligutom/PRism/issues/335)).
- **Smaller items** - overflow tooltip for avatar stacks ([#341](https://github.com/cerinoligutom/PRism/issues/341)), conversation cache refresh on sync ([#337](https://github.com/cerinoligutom/PRism/issues/337)), multi-account `threads_involved` union ([#338](https://github.com/cerinoligutom/PRism/issues/338)), more `StatusTimelineTab` events ([#342](https://github.com/cerinoligutom/PRism/issues/342)), and the `prism://` deep-link URL scheme ([#339](https://github.com/cerinoligutom/PRism/issues/339)).

Quiet hours ([#328](https://github.com/cerinoligutom/PRism/issues/328)) and per-account notification overrides ([#329](https://github.com/cerinoligutom/PRism/issues/329)) were dropped. A "Mark all read" action ([#336](https://github.com/cerinoligutom/PRism/issues/336)) shipped, then went away when ADR [0033](https://github.com/cerinoligutom/PRism/blob/main/docs/adr/0033-single-attention-dot-and-action-scoped-clearing.md) reduced each row to one attention dot.

What's left before the v1.0.0 tag is the one-time setup in [Releasing](Releasing#one-time-setup-before-the-first-release) ([#323](https://github.com/cerinoligutom/PRism/issues/323)).

## Out of scope for v1

Deferred to post-v1; tracked separately when committed:

- Write actions (approve, comment, merge, request changes, resolve threads).
- Inline diff viewer.
- Non-GitHub platforms (GitLab, Bitbucket, Azure DevOps).
- AI features (review summaries, suggestion assist, auto-categorisation).
- Mobile or web companion.
- Team analytics dashboards.
- Custom automation rules / workflow triggers.
- Shared / synced team views.
- Webhook-driven real-time updates (would require a hosted relay).
- GitHub App auth.
- Signing in to GitHub Enterprise Server.

## Possible post-v1 directions

Not commitments — see [Architecture](Architecture) for the v1 boundaries:

- GitHub App auth, for read-only permissions.
- Signing in to GitHub Enterprise Server.
- Lightweight write actions (approve, comment, mark thread resolved).
- Inline diff viewer.
- Multi-platform expansion.
- Webhook-backed real-time updates via a hosted relay.
- AI summarisation, suggested review priorities, thread digests.
- Opt-in team analytics.
- Shared team views / synced filters.
- Mobile companion app.
