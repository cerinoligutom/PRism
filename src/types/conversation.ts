/**
 * Frontend mirrors of the Rust DTO types in
 * `src-tauri/src/conversation/types.rs`.
 *
 * The serde rename in Rust emits `kebab-case` for the enum (`ThreadState`),
 * so the string union below matches the wire shape exactly. Field names are
 * `snake_case` because Rust serde emits them verbatim from struct fields.
 *
 * Keep this file in lock-step with `conversation/types.rs` and the
 * "Tauri command surface" section of `docs/contracts/conversation-depth.md`.
 */

import type { DashboardPullRequest } from "./dashboard";

export type ThreadState = "unresolved" | "resolved" | "outdated";

export interface ThreadHeadComment {
  readonly author_login: string;
  /** GitHub avatar URL resolved from the local `users` cache. `null` when the
   * sync cycle hasn't seen this login yet — the frontend falls back to the
   * initials avatar. See ADR 0013. */
  readonly avatar_url: string | null;
  readonly body_text: string;
  /** Unix seconds. */
  readonly created_at: number;
  /** GitHub permalink for the head comment. Equals `PullRequestThread.url`
   * (the thread permalink is derived from the head comment per issue
   * #115). `null` for rows written before that column existed. */
  readonly url: string | null;
}

export interface PullRequestThread {
  readonly id: number;
  readonly node_id: string;
  readonly pull_request_id: number;
  readonly state: ThreadState;
  readonly path: string | null;
  readonly line: number | null;
  readonly start_line: number | null;
  readonly original_line: number | null;
  readonly reply_count: number;
  readonly head_comment: ThreadHeadComment | null;
  /** Unix seconds. */
  readonly created_at: number | null;
  /** Unix seconds. */
  readonly resolved_at: number | null;
  /** Unix seconds. */
  readonly last_reply_at: number | null;
  /** True when the active account's login appears anywhere in the thread. */
  readonly is_involved: boolean;
  /** Resolved-state flag carried separately from `state` so the frontend can
   * pick the four-state icon palette `(is_resolved, is_involved)` without
   * losing the orthogonal `is_outdated` cue. See issue #102. */
  readonly is_resolved: boolean;
  /** `is_outdated` mirror so the frontend can apply the dim treatment + badge
   * regardless of which bucket the four-state icon resolves to. */
  readonly is_outdated: boolean;
  /** GitHub permalink for the thread; powers the per-thread
   * "Open in GitHub" action. `null` for rows written before the column
   * existed. */
  readonly url: string | null;
  /** True when this thread has activity the active account hasn't seen yet.
   * Derived by `conversation::query::list_pr_threads` against the viewer's
   * `pull_request_viewer_relations.read_at` watermark — see issue #158.
   * Always `false` when no account is in scope (anonymous read). */
  readonly unread: boolean;
  /** Unified-diff hunk GitHub attaches to every inline review comment in the
   * thread. Persisted once per thread by the lazy hydrator; rendered as the
   * file-context block above each thread card. `null` until the hydrator has
   * run for the PR (legacy rows + PRs whose drawer has never been opened).
   * See issue #162. */
  readonly diff_hunk: string | null;
}

export interface CommentBreakdown {
  readonly review: number;
  readonly issue: number;
  readonly summary: number;
  readonly total: number;
}

/** Per-state count of submitted reviews. `pending` reviews are excluded
 * because they aren't visible to anyone but the reviewer yet. State buckets
 * mirror the GraphQL `PullRequestReviewState` constants. */
export interface ReviewsSummary {
  readonly approved: number;
  readonly changes_requested: number;
  readonly commented: number;
  readonly dismissed: number;
  /** Sum of the four buckets above. */
  readonly total: number;
}

export interface ConversationStats {
  readonly threads_total: number;
  readonly threads_unresolved: number;
  readonly threads_resolved: number;
  readonly threads_outdated: number;
  /** Four-bucket breakdown matching the dashboard `ThreadsSummary`. Sourced
   * from `pull_requests.threads_*_*` so the conversation surface's bar
   * renders identically to the dashboard row's (issue #102, ADR 0012). */
  readonly threads_unresolved_involved: number;
  readonly threads_unresolved_uninvolved: number;
  readonly threads_resolved_involved: number;
  readonly threads_resolved_uninvolved: number;
  /** Unix seconds; null when no active threads. */
  readonly oldest_unresolved_at: number | null;
  /** Average seconds between replies; null when no thread has a reply. */
  readonly avg_response_seconds: number | null;
  /** `[0.0, 1.0]`. */
  readonly resolution_rate: number;
  readonly comment_breakdown: CommentBreakdown;
  /** Distinct authors across review comments, issue comments, and submitted
   * reviews. Reviewers whose only review is `PENDING` aren't counted. */
  readonly participants: number;
  /** Per-state count of submitted reviews; powers the "Reviews submitted"
   * tile and its tooltip breakdown. */
  readonly reviews_summary: ReviewsSummary;
  /** Unix seconds; null when no comments / reviews exist. The conversation
   * stats card renders this relative ("3h ago"). */
  readonly last_activity_at: number | null;
}

export interface PullRequestReview {
  readonly id: number;
  readonly node_id: string;
  readonly author_login: string;
  /** GitHub avatar URL for `author_login`; see ADR 0013. */
  readonly avatar_url: string | null;
  /** `APPROVED | CHANGES_REQUESTED | COMMENTED | DISMISSED | PENDING`. */
  readonly state: string;
  readonly body: string | null;
  /** Pre-rendered HTML from GitHub for the review summary body. Rendered via
   * `PRismMarkdown`; falls back to plain `body` when `null` (legacy rows).
   * See ADR 0014 and issue #138. */
  readonly body_html: string | null;
  /** Unix seconds. */
  readonly submitted_at: number | null;
  /** GitHub permalink for the review (`PullRequestReview.url`). Used by the
   *  Reviews tab's per-review "Open in GitHub" action. `null` for rows
   *  written before migration 0011. */
  readonly url: string | null;
}

export interface ThreadComment {
  readonly id: number;
  readonly thread_id: number;
  readonly author_login: string;
  /** GitHub avatar URL for `author_login`; see ADR 0013. */
  readonly avatar_url: string | null;
  readonly body: string;
  /** Pre-rendered HTML from GitHub for the comment body. Rendered via
   * `PRismMarkdown`; falls back to plain `body` when `null` (legacy rows).
   * See ADR 0014 and issue #138. */
  readonly body_html: string | null;
  /** Unix seconds. */
  readonly created_at: number;
  readonly line: number | null;
  /** `LEFT | RIGHT`. */
  readonly side: string | null;
  /** GitHub permalink for the comment. Powers the per-comment "Open in
   * GitHub" icon button on the expanded thread view. `null` for rows
   * written before issue #115. */
  readonly url: string | null;
}

export interface IssueComment {
  readonly id: number;
  readonly author_login: string;
  /** GitHub avatar URL for `author_login`; see ADR 0013. */
  readonly avatar_url: string | null;
  readonly body: string;
  /** Pre-rendered HTML from GitHub for the issue-comment body. Captured for
   * parity; not yet rendered on the conversation surface. See ADR 0014. */
  readonly body_html: string | null;
  /** Unix seconds. */
  readonly created_at: number;
  /** GitHub permalink for the issue comment. Captured for parity; not yet
   * rendered on the conversation surface (M3 contract). See issue #115. */
  readonly url: string | null;
}

/** The PR that a conversation belongs to, whatever its state. */
export type PullRequestSummary = Pick<
  DashboardPullRequest,
  | "id"
  | "number"
  | "title"
  | "url"
  | "repo"
  | "state"
  | "is_draft"
  | "mergeable"
  | "review_decision"
  | "author_login"
  | "author_avatar_url"
  | "created_at"
  | "updated_at"
  | "latest_status_change_at"
  | "ci"
>;

export interface HydratedConversation {
  readonly pull_request_id: number;
  readonly pull_request: PullRequestSummary;
  /** The accounts that the PR concerns, whatever its state, or the ones that
   * only track its repository if there are none. */
  readonly account_ids: readonly number[];
  /** False until a sync has fetched the PR for the first time, so there may be
   * more to it than the empty lists say. */
  readonly is_fetched: boolean;
  readonly threads: readonly PullRequestThread[];
  readonly thread_comments: readonly ThreadComment[];
  readonly issue_comments: readonly IssueComment[];
  readonly reviews: readonly PullRequestReview[];
  readonly stats: ConversationStats;
}

/**
 * One persisted row from `timeline_events`. Mirrors the Rust
 * `TimelineEventRecord` DTO. The `event_type` is the GitHub wire name: the
 * seven ADR 0007 status-change events (`ready_for_review`,
 * `convert_to_draft`, `review_requested`, `reviewed`, `merged`, `closed`,
 * `reopened`) plus the ADR 0027 renderable set (`assigned`, `unassigned`,
 * `labeled`, `unlabeled`, `milestoned`, `demilestoned`,
 * `head_ref_force_pushed`, `base_ref_changed`, `locked`, `unlocked`).
 *
 * `review_state` is populated only on `reviewed` events (`APPROVED` /
 * `CHANGES_REQUESTED` / `COMMENTED` / `DISMISSED`). `subject` is populated on
 * the ADR 0027 events that carry a secondary string (the label name, the
 * assignee login, the milestone title), and on `review_requested` (the login of
 * the user who was asked).
 */
export interface TimelineEventRecord {
  readonly event_type: string;
  readonly actor_login: string | null;
  /** GitHub avatar URL for `actor_login`; see ADR 0013. */
  readonly actor_avatar_url: string | null;
  /** Unix seconds. */
  readonly created_at: number;
  readonly review_state: string | null;
  /** Secondary string for the events that have one; see Rust DTO. */
  readonly subject: string | null;
}

/**
 * Detail-surface selector value. Inline expansion was considered as a
 * third surface and cancelled before launch — see ADR 0011.
 */
export type PrDetailSurface = "drawer" | "route";
