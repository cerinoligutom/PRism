// Generated from src-tauri/crates/core/src/model by the test `typescript`.
// Change the Rust types and run:
//   UPDATE_TYPES=1 cargo test --manifest-path src-tauri/Cargo.toml -p prism-core --test typescript

export type Person = { login: string, avatar_url: string | null, is_bot: boolean, };

/**
 * A person or a team that can review.
 */
export type Reviewer = { kind: ReviewerKind, 
/**
 * A login, or `acme/platform` for a team. Empty when it's hidden.
 */
name: string, avatar_url: string | null, };

export type ReviewerKind = "person" | "bot" | "team" | "hidden";

export type Label = { name: string, 
/**
 * Six hex digits, without a `#`.
 */
color: string, };

export type State = "open" | "merged" | "closed";

export type QueuePosition = { 
/**
 * 1 is next.
 */
position: number, entered_at: number, estimated_seconds: number | null, };

/**
 * Where a pull request sits in a stack, counted from the bottom.
 */
export type StackPosition = { position: number, size: number, };

export type CheckState = "none" | "running" | "passed" | "failed";

export type CheckRun = { name: string, 
/**
 * The workflow it belongs to, if it's a GitHub Actions job.
 */
workflow: string | null, outcome: CheckOutcome, started_at: number | null, finished_at: number | null, url: string | null, };

/**
 * In the order they're listed.
 */
export type CheckOutcome = "failed" | "action_required" | "cancelled" | "running" | "queued" | "passed" | "neutral" | "skipped";

export type ReviewState = "approved" | "changes_requested" | "commented" | "dismissed" | "unsubmitted";

export type Event = { kind: EventKind, at: number, actor: Person | null, 
/**
 * Who was asked to review, for the two review request events.
 */
reviewer: Reviewer | null, 
/**
 * The first line of a commit, or the reason that was given.
 */
text: string | null, };

export type EventKind = "committed" | "force_pushed" | "marked_ready" | "marked_draft" | "review_requested" | "review_request_removed" | "review_dismissed" | "auto_merge_enabled" | "auto_merge_disabled" | "queued" | "dequeued" | "merged" | "closed" | "reopened";

/**
 * Every open pull request that isn't archived.
 */
export type Inbox = { 
/**
 * Goes up with every change.
 */
revision: number, 
/**
 * Most recently updated first.
 */
rows: Array<Row>, 
/**
 * How many pull requests have something new for you. This is the number on
 * the app icon and next to "Inbox".
 */
new_count: number, };

/**
 * A pull request as one account sees it.
 */
export type PullRequestKey = { account_id: number, 
/**
 * GitHub's node id.
 */
id: string, };

/**
 * One pull request in a list.
 */
export type Row = { key: PullRequestKey, owner: string, repo: string, number: number, url: string, title: string, author: Person | null, 
/**
 * You wrote it, or a bot wrote it and it's assigned to you.
 */
is_yours: boolean, 
/**
 * Where it is in the inbox. `None` when nothing about it involves you now.
 */
section: Section | null, 
/**
 * What it asks of you, the most important first.
 */
asks: Array<Ask>, 
/**
 * At least one of the asks is new.
 */
is_new: boolean, 
/**
 * What has to happen before it's your turn again.
 */
waiting: Array<Waiting>, state: State, status: Status, status_since: number, lists: Lists, reviewers: Array<ReviewerState>, threads: ThreadCounts, checks: CheckCounts, has_conflicts: boolean, auto_merge: boolean, queue: QueuePosition | null, stack: StackPosition | null, labels: Array<Label>, assignees: Array<Person>, base_branch: string, head_branch: string, additions: number, deletions: number, changed_files: number, 
/**
 * In threads, in the general conversation and in review summaries.
 */
comments: number, opened_at: number, updated_at: number, closed_at: number | null, archived_at: number | null, 
/**
 * Another account shows the same pull request, with more to do. Left out
 * when all accounts are shown together.
 */
is_duplicate: boolean, };

/**
 * The parts of the inbox. A pull request is in one of them at most.
 */
export type Section = "needs_reply" | "needs_review" | "needs_action" | "ready_to_merge" | "team_review" | "waiting" | "drafts" | "merging";

/**
 * One reason a pull request needs you, and where.
 */
export type Ask = { 
/**
 * Names what happened. When something newer happens the key is different,
 * which is how the ask becomes new again.
 */
key: string, kind: AskKind, 
/**
 * Who did it. `None` when it was nobody in particular, such as a failed
 * check, or when the account no longer exists.
 */
person: Person | null, at: number, 
/**
 * You haven't seen it, and the settings say it's worth a dot.
 */
is_new: boolean, 
/**
 * The thread it's in.
 */
thread: string | null, 
/**
 * The comment or review it's about.
 */
comment: string | null, path: string | null, line: number | null, 
/**
 * What they wrote. `None` when there's no text.
 */
excerpt: string | null, 
/**
 * How many there are of what `kind` says it counts. Otherwise 1.
 */
count: number, 
/**
 * The names `kind` says it lists. Otherwise empty.
 */
names: Array<string>, 
/**
 * Where it is on GitHub.
 */
url: string, };

export type AskKind = "mention" | "reply" | "thread" | "comment" | "follow_up" | "review_requested" | "review_again" | "unsubmitted_review" | "team_review" | "changes_requested" | "checks_failed" | "conflicts" | "behind" | "blocked" | "ready";

/**
 * What someone else, or GitHub, still has to do.
 */
export type Waiting = { kind: WaitingKind, 
/**
 * Since when, if that's known.
 */
since: number | null, 
/**
 * Who it's waiting for.
 */
reviewers: Array<Reviewer>, 
/**
 * Checks that finished, or the position in the merge queue.
 */
done: number, 
/**
 * All checks.
 */
total: number, };

export type WaitingKind = "review" | "nobody_asked" | "checks" | "auto_merge" | "maintainer" | "queue" | "author";

/**
 * The state shown as a word, together with how long it has been that way.
 */
export type Status = "draft" | "in_review" | "changes_requested" | "approved" | "queued" | "merged" | "closed";

/**
 * The lists in the sidebar that a pull request is on.
 */
export type Lists = { authored: boolean, 
/**
 * You or one of your teams was asked to review.
 */
review_requested: boolean, assigned: boolean, involved: boolean, tracked: boolean, };

export type ReviewerState = { reviewer: Reviewer, is_you: boolean, progress: ReviewerProgress, 
/**
 * When they were asked, or when they reviewed.
 */
at: number | null, };

export type ReviewerProgress = "pending" | "approved" | "changes_requested" | "commented" | "dismissed";

/**
 * Every thread is counted once.
 */
export type ThreadCounts = { 
/**
 * Waiting for your answer.
 */
needs_you: number, 
/**
 * Not resolved, and not waiting for you.
 */
open: number, resolved: number, };

export type CheckCounts = { state: CheckState, total: number, passed: number, failed: number, running: number, };

export type PullRequestDetail = { 
/**
 * The same as in the list, so the two can't disagree.
 */
row: Row, 
/**
 * HTML from GitHub. The window cleans it before showing it.
 */
description: string, 
/**
 * The ones that need you first, then the open ones, then the resolved
 * ones. Within those, the most recently active first.
 */
threads: Array<ThreadDetail>, 
/**
 * The general conversation and the reviews, oldest first.
 */
stream: Array<StreamEntry>, checks: Array<CheckRun>, 
/**
 * Oldest first.
 */
events: Array<Event>, stats: Stats, 
/**
 * When this was fetched from GitHub.
 */
fetched_at: number, };

export type ThreadDetail = { id: string, url: string, path: string, line: number | null, state: ThreadState, is_outdated: boolean, resolved_by: Person | null, 
/**
 * The key of the ask it belongs to, if it needs you.
 */
ask: string | null, 
/**
 * The code around it, as a diff.
 */
hunk: string, comments: Array<CommentDetail>, };

export type ThreadState = "needs_you" | "open" | "resolved";

export type CommentDetail = { id: string, url: string, author: Person | null, at: number, html: string, 
/**
 * It's part of an ask you haven't seen.
 */
is_new: boolean, };

export type StreamEntry = { kind: StreamKind, 
/**
 * Set for a review.
 */
review: ReviewState | null, comment: CommentDetail, };

export type StreamKind = "comment" | "review";

export type Stats = { 
/**
 * Comments in threads by people, including deleted accounts.
 */
thread_comments: number, 
/**
 * Comments in the general discussion by people, including deleted accounts.
 */
general_comments: number, 
/**
 * Submitted review summaries by people, including deleted accounts.
 */
review_summaries: number, 
/**
 * Comments and review summaries by bots, in those same three places.
 */
bot_comments: number, 
/**
 * Everyone who commented or reviewed, without bots. The most active first.
 */
participants: Array<Person>, 
/**
 * Submitted reviews by people, including deleted accounts.
 */
reviews: number, 
/**
 * Those of them that approved it, and those that requested changes.
 */
approvals: number, change_requests: number, threads: number, threads_resolved: number, 
/**
 * When the oldest thread that isn't resolved was started.
 */
oldest_open_thread_at: number | null, 
/**
 * The median time until another person answers in a thread a person started.
 */
response_seconds: number | null, 
/**
 * From being ready for review until the first review by someone else.
 */
first_review_seconds: number | null, 
/**
 * Who gave that review.
 */
first_review_by: Person | null, 
/**
 * The newest comment or submitted review by a person, or by a bot if no
 * person wrote anything.
 */
last_comment_at: number | null, };

/**
 * The time the stats are about. The window makes it, because the days start at
 * midnight where you are.
 */
export type WorkSpan = { 
/**
 * Where the time before it starts, which it's compared with. That time
 * ends at the first edge.
 */
previous_from: number, 
/**
 * Where each part starts, oldest first, and last of all where the last one
 * ends. There's a bar for each part.
 */
edges: Array<number>, };

export type WorkStats = { now: WorkNumbers, 
/**
 * The same for the time before.
 */
before: WorkNumbers, 
/**
 * One for each part of the span.
 */
parts: Array<WorkPart>, 
/**
 * The one with the most of your work first.
 */
repositories: Array<WorkRepository>, 
/**
 * Without bots. The one you worked with most first.
 */
people: Array<WorkPerson>, 
/**
 * Your own that were merged, the newest first.
 */
merged: Array<WorkItem>, 
/**
 * Other people's that you reviewed, the newest first.
 */
reviewed: Array<WorkItem>, };

/**
 * Bots never count as reviewers. Every number of seconds is a median.
 */
export type WorkNumbers = { 
/**
 * Your own pull requests.
 */
opened: number, merged: number, 
/**
 * Closed without being merged.
 */
closed: number, 
/**
 * Lines in what was merged.
 */
additions: number, deletions: number, 
/**
 * Merged ones that somebody else had reviewed.
 */
merged_after_review: number, 
/**
 * Those of them that nobody had requested changes on.
 */
merged_first_try: number, 
/**
 * From being ready for review until it was merged.
 */
merge_seconds: number | null, 
/**
 * From being ready for review until somebody else's first review.
 */
first_review_seconds: number | null, 
/**
 * Other people's pull requests that you reviewed, each once.
 */
reviewed: number, 
/**
 * Your last verdict on each. The three add up to `reviewed`.
 */
approved: number, changes_requested: number, commented: number, 
/**
 * Your comments on the code in those reviews.
 */
code_comments: number, 
/**
 * From being asked by name until you reviewed.
 */
answer_seconds: number | null, };

export type WorkPart = { from: number, merged: number, reviewed: number, };

export type WorkRepository = { owner: string, name: string, merged: number, reviewed: number, merge_seconds: number | null, };

export type WorkPerson = { person: Person, 
/**
 * How many of yours they reviewed.
 */
reviewed_yours: number, 
/**
 * How many of theirs you reviewed.
 */
you_reviewed: number, };

export type WorkItem = { 
/**
 * GitHub's id, the same as in a pull request's key.
 */
id: string, owner: string, repo: string, number: number, url: string, title: string, author: Person | null, state: State, is_draft: boolean, additions: number, deletions: number, 
/**
 * When it was merged, or when you last reviewed it.
 */
at: number, 
/**
 * How long it took until it was merged, or until you reviewed it.
 */
seconds: number | null, 
/**
 * For a merged one, `approved` when it went through without a request for
 * changes, and `None` when nobody else reviewed it. For a reviewed one, your
 * last verdict.
 */
verdict: ReviewState | null, };

/**
 * How much of your past pull requests is there for one account.
 */
export type HistoryStatus = { account_id: number, 
/**
 * Everything since then is there. `None` when nothing is yet.
 */
known_since: number | null, 
/**
 * When PRism last looked for changes.
 */
refreshed_at: number | null, 
/**
 * Set while it's loading.
 */
progress: Progress | null, 
/**
 * Why the last attempt failed. `None` once one succeeds.
 */
problem: SyncProblem | null, };

export type ActivityItem = { pull_request: PullRequestKey, owner: string, repo: string, number: number, title: string, 
/**
 * The branch it would merge into, taken from the stored facts.
 */
base_branch: string, 
/**
 * As it was when it came up.
 */
ask: Ask, state: ActivityState, };

export type ActivityState = "new" | "seen" | "over";

/**
 * A connected GitHub account. Its tokens are in the keychain and never here.
 */
export type Account = { id: number, login: string, 
/**
 * What the person calls it, such as "Work". The login if they didn't say.
 */
label: string, avatar_url: string | null, scopes: Array<string>, };

export type Repository = { owner: string, name: string, is_private: boolean, 
/**
 * Every open pull request in it is shown, not only yours.
 */
is_tracked: boolean, };

/**
 * What a sign-in is for.
 */
export type SignInTarget = { "kind": "new", label: string, } | { "kind": "existing", account_id: number, };

/**
 * What the person needs to approve the sign-in on GitHub.
 */
export type SignInPrompt = { user_code: string, verification_uri: string, };

/**
 * Why signing in or removing an account didn't work.
 */
export type AccountError = { "kind": "network" } | { "kind": "cancelled" } | { "kind": "declined" } | { "kind": "code_expired" } | { "kind": "build_not_accepted" } | { "kind": "refused", code: string, } | { "kind": "missing_scopes", missing: Array<string>, } | { "kind": "different_login", expected: string, actual: string, } | { "kind": "already_connected", login: string, label: string, } | { "kind": "not_found" } | { "kind": "keychain_unavailable", hint: string, } | { "kind": "keychain_denied" } | { "kind": "internal" };

export type Settings = { 
/**
 * Each section once, in the order they're shown.
 */
sections: Array<SectionSetting>, 
/**
 * The inbox folds away pull requests that weren't updated for this many
 * days. 0 shows all of them.
 */
recent_days: number, signals: Signals, 
/**
 * Show a desktop notification for everything in `signals`.
 */
notifications: boolean, 
/**
 * Show PRism's icon in the menu bar, or in the notification area on Windows
 * and Linux.
 */
tray_icon: boolean, tray_menu: TrayMenu, 
/**
 * Windows and Linux: the person was told that closing the window doesn't
 * end PRism.
 */
told_it_keeps_running: boolean, views: Array<View>, 
/**
 * Closed and merged pull requests go to the archive after this many days
 * without an update. 0 turns that off.
 */
archive_after_days: number, 
/**
 * The pause between two syncs. 0 syncs only when asked to.
 */
sync_seconds: number, check_for_updates: boolean, 
/**
 * The version whose changes were shown last.
 */
last_seen_version: string | null, };

export type SectionSetting = { section: Section, visible: boolean, };

/**
 * What deserves a dot, counts in the badge and sends a notification. What's
 * off still shows in the inbox.
 */
export type Signals = { 
/**
 * Mentions, replies and comments.
 */
conversations: boolean, reviews: boolean, team_reviews: boolean, changes_requested: boolean, 
/**
 * Failed checks, conflicts, and anything else that blocks a merge.
 */
problems: boolean, ready: boolean, };

/**
 * How the menu of PRism's icon lists pull requests.
 */
export type TrayMenu = { layout: TrayLayout, 
/**
 * The row says who wants what and where, too. macOS puts that on a second
 * line, Windows and Linux at the end of the only one.
 */
full_rows: boolean, 
/**
 * What stands at the end of a row while `full_rows` is off.
 */
row_end: TrayRowEnd, 
/**
 * How many pull requests the menu shows at once. The others open from a row
 * of their own.
 */
limit: number, };

/**
 * What the menu is made of.
 */
export type TrayLayout = "folded" | "sections" | "list";

/**
 * What stands at the end of a row in the menu.
 */
export type TrayRowEnd = "place" | "person" | "age" | "nothing";

/**
 * A saved search.
 */
export type View = { id: string, name: string, list: ListName, 
/**
 * What's in the search field. The window works out what it matches.
 */
query: string, group: Group, sort: Sort, };

export type ListName = "authored" | "review_requested" | "assigned" | "involved" | "tracked" | "all";

export type Group = "none" | "repository";

export type Sort = "updated" | "newest" | "oldest" | "longest";

export type SyncStatus = { account_id: number, phase: SyncPhase, last_synced_at: number | null, next_sync_at: number | null, 
/**
 * Set while a first sync, or another long one, is loading pull requests.
 */
progress: Progress | null, 
/**
 * Why the last attempt failed. `None` once one succeeds.
 */
problem: SyncProblem | null, 
/**
 * Pull requests GitHub wouldn't hand over, such as `acme/web#12`.
 */
unreadable: Array<string>, budget: Budget | null, };

export type SyncPhase = "waiting" | "syncing";

export type SyncProblem = "offline" | "signed_out" | "rate_limited" | "outage" | "keychain" | "unexpected";

export type Progress = { done: number, total: number, };

/**
 * How much of GitHub's hourly allowance is left.
 */
export type Budget = { limit: number, remaining: number, resets_at: number, };

export type AppInfo = { version: string, 
/**
 * The first characters of the commit it was built from, or `unknown`.
 */
commit: string, 
/**
 * RFC 3339, or `unknown`.
 */
built_at: string, 
/**
 * `macos`, `windows` or `linux`.
 */
os: string, arch: string, };

/**
 * A newer version that can be installed.
 */
export type Update = { version: string, 
/**
 * Markdown.
 */
notes: string | null, };

/**
 * Whether the system opens PRism when the person logs in.
 */
export type AtLogin = "off" | "on" | "blocked";

/**
 * Sent to the window when someone clicks a notification, picks a pull request
 * from the icon in the menu bar, or follows a `prism://` link.
 */
export type OpenPullRequest = { pull_request: PullRequestKey, 
/**
 * The key of the ask that the notification was about.
 */
ask: string | null, };

/**
 * Why a command failed. The details are in the log, because they mean nothing
 * to the person using PRism.
 */
export type CommandError = { "kind": "not_found" } | { "kind": "internal" };
