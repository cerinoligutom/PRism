import type {
  CheckRun,
  CommentDetail,
  Event,
  Person,
  PullRequestDetail,
  Row,
  Stats,
  StreamEntry,
  ThreadDetail,
} from "../types";
import { PEOPLE } from "./people";
import { DAY, HOUR, MINUTE } from "./rows";
import { stressDetail } from "./stress";

const RICH_IDS: ReadonlySet<string> = new Set([
  "PR_kwDO_mock_482",
  "PR_kwDO_mock_97",
  "PR_kwDO_mock_1204",
  "PR_kwDO_mock_1188",
  "PR_kwDO_mock_101",
  "PR_kwDO_mock_1195",
  "PR_kwDO_mock_480",
]);

type DetailParts = Pick<
  PullRequestDetail,
  "description" | "threads" | "stream" | "checks" | "events" | "stats"
>;

function comment(
  id: string,
  url: string,
  author: Person,
  at: number,
  html: string,
  isNew = false,
): CommentDetail {
  return { id, url, author, at, html, is_new: isNew };
}

function streamComment(commentDetail: CommentDetail): StreamEntry {
  return { kind: "comment", review: null, comment: commentDetail };
}

function statsFromRow(row: Row, overrides: Partial<Stats>): Stats {
  return {
    thread_comments: row.threads.needs_you + row.threads.open + row.threads.resolved,
    general_comments: row.comments,
    review_summaries: 1,
    participants: [row.author ?? PEOPLE.you],
    reviews: 1,
    threads: row.threads.needs_you + row.threads.open + row.threads.resolved,
    threads_resolved: row.threads.resolved,
    oldest_open_thread_at: row.updated_at,
    response_seconds: 3 * HOUR,
    first_review_seconds: 19 * HOUR,
    last_activity_at: row.updated_at,
    ...overrides,
  };
}

function checkRun(
  row: Row,
  name: string,
  outcome: CheckRun["outcome"],
  startedAt: number,
  finishedAt: number | null,
): CheckRun {
  return {
    name,
    workflow: "CI",
    outcome,
    started_at: startedAt,
    finished_at: finishedAt,
    url: `${row.url}/checks`,
  };
}

function detail482(row: Row, now: number): DetailParts {
  const reply = row.asks.find((ask) => ask.kind === "reply");
  const mention = row.asks.find((ask) => ask.kind === "mention");
  const threadAsk = row.asks.find((ask) => ask.kind === "thread");
  const threads: ThreadDetail[] = [
    {
      id: "thread-worker",
      url: `${row.url}#discussion_r1`,
      path: "src-tauri/src/sync/worker.rs",
      line: 142,
      state: "needs_you",
      is_outdated: false,
      resolved_by: null,
      ask: reply?.key ?? null,
      hunk: "     let page = client.fetch(cursor).await?;\n-    self.cursor = page.next;\n+    batch.push(page, cursor.take());\n+    self.retry.reset();",
      comments: [
        comment(
          "c1",
          `${row.url}#r1`,
          PEOPLE.ben,
          now - 2 * DAY,
          "<p>Could we keep the cursor in the batch and not pass it through every function? It's hard to see which call owns the page state.</p>",
        ),
        comment(
          "c2",
          `${row.url}#r2`,
          PEOPLE.you,
          now - 5 * HOUR,
          "<p>Moved it into <code>Batch</code>. The retry resets it now.</p>",
        ),
        comment(
          "c3",
          `${row.url}#r3`,
          PEOPLE.ben,
          now - 4 * HOUR,
          "<p>That works for the first page, but what happens to the cursor when the batch is retried after a 502?</p>",
          true,
        ),
      ],
    },
    {
      id: "thread-scheduler",
      url: `${row.url}#discussion_r2`,
      path: "src-tauri/src/sync/scheduler.rs",
      line: 88,
      state: "needs_you",
      is_outdated: false,
      resolved_by: null,
      ask: mention?.key ?? null,
      hunk: "+    let pause = settings.interval.max(MIN_PAUSE);",
      comments: [
        comment(
          "c4",
          `${row.url}#r4`,
          PEOPLE.chi,
          now - 6 * HOUR,
          '<p><span class="mention">@you</span> can you confirm that the interval is also used while backing off?</p>',
          true,
        ),
      ],
    },
    {
      id: "thread-nit",
      url: `${row.url}#discussion_r4`,
      path: "src-tauri/src/sync/worker.rs",
      line: 20,
      state: "needs_you",
      is_outdated: false,
      resolved_by: null,
      ask: threadAsk?.key ?? null,
      hunk: "+    let next_cursor = page.next;\n-    let cursor = page.next;",
      comments: [
        comment(
          "c7",
          `${row.url}#r7`,
          PEOPLE.ben,
          now - 22 * HOUR,
          "<p>Small nit: rename cursor to next_cursor.</p>",
        ),
      ],
    },
    {
      id: "thread-resolved",
      url: `${row.url}#discussion_r3`,
      path: "src-tauri/src/sync/worker.rs",
      line: 40,
      state: "resolved",
      is_outdated: false,
      resolved_by: PEOPLE.you,
      ask: null,
      hunk: "-    let limit = batch.len();\n+    let limit = batch.capacity();",
      comments: [
        comment(
          "c5",
          `${row.url}#r5`,
          PEOPLE.ben,
          now - DAY,
          "<p>Should this be capacity?</p>",
        ),
        comment(
          "c6",
          `${row.url}#r6`,
          PEOPLE.you,
          now - 22 * HOUR,
          "<p>Yes, fixed.</p>",
        ),
      ],
    },
  ];
  const stream: StreamEntry[] = [
    streamComment(
      comment(
        "s1",
        `${row.url}#issuecomment-1`,
        PEOPLE.you,
        now - 3 * DAY,
        "<p>Every sync asks for the same pages again. This keeps the answer for each cursor pair, and asks only for what changed.</p><p>Fixes #470.</p>",
      ),
    ),
    streamComment(
      comment(
        "s2",
        `${row.url}#issuecomment-2`,
        PEOPLE.chi,
        now - DAY,
        "<p>Tried it on the big account, down from 14 requests to 3.</p>",
      ),
    ),
    {
      kind: "review",
      review: "changes_requested",
      comment: comment(
        "s3",
        `${row.url}#pullrequestreview-1`,
        PEOPLE.ben,
        now - 4 * HOUR,
        "<p>Almost there. One thing about the cursor.</p>",
      ),
    },
  ];
  const checks: CheckRun[] = [
    checkRun(row, "test (macos)", "passed", now - 10 * MINUTE, now - 4 * MINUTE),
    checkRun(row, "test (ubuntu)", "passed", now - 10 * MINUTE, now - 3 * MINUTE),
    checkRun(row, "lint", "passed", now - 10 * MINUTE, now - 5 * MINUTE),
    checkRun(row, "typecheck", "passed", now - 10 * MINUTE, now - 6 * MINUTE),
  ];
  const events: Event[] = [
    {
      kind: "review_requested",
      at: now - 3 * DAY,
      actor: PEOPLE.you,
      reviewer: { kind: "person", name: "ben-okafor", avatar_url: PEOPLE.ben.avatar_url },
      text: null,
    },
    {
      kind: "review_requested",
      at: now - 3 * DAY,
      actor: PEOPLE.you,
      reviewer: { kind: "person", name: "chi", avatar_url: PEOPLE.chi.avatar_url },
      text: null,
    },
    {
      kind: "committed",
      at: now - 5 * HOUR,
      actor: PEOPLE.you,
      reviewer: null,
      text: "Keep the cursor in the batch",
    },
    {
      kind: "committed",
      at: now - 4 * HOUR,
      actor: PEOPLE.you,
      reviewer: null,
      text: "Moved the cursor into Batch",
    },
  ];
  return {
    description:
      "<p>Every sync asks GitHub for the same pages again. This remembers the answer for each cursor pair and asks only for what changed.</p>",
    threads,
    stream,
    checks,
    events,
    stats: statsFromRow(row, {
      thread_comments: 21,
      general_comments: 9,
      review_summaries: 4,
      participants: [PEOPLE.ben, PEOPLE.chi, PEOPLE.you, PEOPLE.ada, PEOPLE.dana, PEOPLE.emeka],
      reviews: 5,
      threads: 12,
      threads_resolved: 7,
      oldest_open_thread_at: now - 2 * DAY - 4 * HOUR,
      response_seconds: 3 * HOUR,
      first_review_seconds: 19 * HOUR,
      last_activity_at: now - 4 * HOUR,
    }),
  };
}

function detail97(row: Row, now: number): DetailParts {
  const reply = row.asks.find((ask) => ask.kind === "reply");
  return {
    description: "<p>Shows the time the last build finished in the dashboard footer.</p>",
    threads: [
      {
        id: "thread-footer",
        url: `${row.url}#discussion_r1`,
        path: "src/components/Footer.vue",
        line: 31,
        state: "needs_you",
        is_outdated: false,
        resolved_by: null,
        ask: reply?.key ?? null,
        hunk: "-    const stamp = formatLocal(built);\n+    const stamp = formatUtc(built);",
        comments: [
          comment(
            "f1",
            `${row.url}#r1`,
            PEOPLE.ada,
            now - DAY,
            "<p>I'd rather keep UTC here, since support reads these out over the phone. Fine with you?</p>",
            true,
          ),
        ],
      },
    ],
    stream: [
      streamComment(
        comment(
          "comment-follow",
          `${row.url}#issuecomment-follow`,
          PEOPLE.chi,
          now - 20 * HOUR,
          "<p>Happy to take the next part if you're busy.</p>",
        ),
      ),
      streamComment(
        comment(
          "comment-97-2",
          `${row.url}#issuecomment-2`,
          PEOPLE.dana,
          now - 18 * HOUR,
          "<p>I can check the build once it finishes.</p>",
        ),
      ),
    ],
    checks: [
      checkRun(row, "test (ubuntu)", "passed", now - 20 * MINUTE, now - 12 * MINUTE),
      checkRun(row, "build", "running", now - 12 * MINUTE, null),
    ],
    events: [
      {
        kind: "committed",
        at: now - 2 * HOUR,
        actor: PEOPLE.ada,
        reviewer: null,
        text: "Use UTC in the footer",
      },
    ],
    stats: statsFromRow(row, {
      thread_comments: 3,
      general_comments: 1,
      review_summaries: 1,
      participants: [PEOPLE.ada, PEOPLE.you, PEOPLE.dana],
      reviews: 2,
      threads: 1,
      threads_resolved: 2,
      oldest_open_thread_at: now - DAY,
      response_seconds: 2 * HOUR,
      first_review_seconds: 6 * HOUR,
    }),
  };
}

function detail1204(row: Row, now: number): DetailParts {
  const request = row.asks.find((ask) => ask.kind === "review_requested");
  return {
    description: "<p>Retries failed webhook deliveries with a pause that grows after each attempt.</p>",
    threads: [
      {
        id: "thread-retry",
        url: `${row.url}#discussion_r1`,
        path: "src/webhooks/retry.rs",
        line: 64,
        state: "open",
        is_outdated: false,
        resolved_by: null,
        ask: request?.key ?? null,
        hunk: "+    let pause = base * 2u64.pow(attempt).min(MAX_PAUSE);",
        comments: [
          comment(
            "w1",
            `${row.url}#r1`,
            PEOPLE.ada,
            now - 4 * HOUR,
            "<p>Should the cap apply to the first attempt too?</p>",
          ),
        ],
      },
    ],
    stream: [
      streamComment(
        comment(
          "w2",
          `${row.url}#issuecomment-1`,
          PEOPLE.emeka,
          now - 5 * HOUR,
          "<p>I kept the old route in place until the new retry queue is live.</p>",
        ),
      ),
    ],
    checks: [
      checkRun(row, "test", "passed", now - 15 * MINUTE, now - 8 * MINUTE),
      checkRun(row, "clippy", "passed", now - 15 * MINUTE, now - 9 * MINUTE),
    ],
    events: [
      {
        kind: "review_requested",
        at: now - 5 * HOUR,
        actor: PEOPLE.emeka,
        reviewer: { kind: "person", name: "you", avatar_url: PEOPLE.you.avatar_url },
        text: null,
      },
    ],
    stats: statsFromRow(row, {
      thread_comments: 1,
      general_comments: 1,
      participants: [PEOPLE.emeka, PEOPLE.ada],
      oldest_open_thread_at: now - 4 * HOUR,
      response_seconds: HOUR,
      first_review_seconds: 2 * HOUR,
    }),
  };
}

function detail1188(row: Row, now: number): DetailParts {
  return {
    description: "<p>Reads feature flags before validating config so a typo fails loudly.</p>",
    threads: [
      {
        id: "thread-flags",
        url: `${row.url}#discussion_r1`,
        path: "src/config/flags.rs",
        line: 22,
        state: "open",
        is_outdated: false,
        resolved_by: null,
        ask: null,
        hunk: "+    let flags = Flags::from_env()?;",
        comments: [
          comment(
            "g1",
            `${row.url}#r1`,
            PEOPLE.farah,
            now - 2 * HOUR,
            "<p>The flags are read before the config is validated, so a typo turns everything off.</p>",
          ),
        ],
      },
    ],
    stream: [
      streamComment(
        comment(
          "general-1188",
          `${row.url}#issuecomment-1`,
          PEOPLE.emeka,
          now - 3 * HOUR,
          "<p>Good catch on the startup order.</p>",
        ),
      ),
      {
        kind: "review",
        review: "changes_requested",
        comment: comment(
          "review-1188",
          `${row.url}#pullrequestreview-1`,
          PEOPLE.farah,
          now - HOUR,
          "<p>The flags are read before the config is validated, so a typo turns everything off. Nothing was pushed since.</p>",
        ),
      },
    ],
    checks: [
      checkRun(row, "integration (postgres)", "failed", now - 45 * MINUTE, now - 40 * MINUTE),
      checkRun(row, "lint", "failed", now - 44 * MINUTE, now - 38 * MINUTE),
      checkRun(row, "test", "passed", now - 45 * MINUTE, now - 37 * MINUTE),
    ],
    events: [
      {
        kind: "committed",
        at: now - 3 * HOUR,
        actor: PEOPLE.you,
        reviewer: null,
        text: "Read flags once at startup",
      },
    ],
    stats: statsFromRow(row, {
      thread_comments: 2,
      general_comments: 3,
      participants: [PEOPLE.farah, PEOPLE.emeka, PEOPLE.you],
      reviews: 2,
      oldest_open_thread_at: now - 2 * HOUR,
      response_seconds: 90 * MINUTE,
      first_review_seconds: 5 * HOUR,
    }),
  };
}

function longDescription(): string {
  const image = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='360' height='90'%3E%3Crect width='360' height='90' rx='8' fill='%232a9d8f'/%3E%3Ctext x='180' y='55' text-anchor='middle' font-family='sans-serif' font-size='22' fill='white'%3ERequest flow%3C/text%3E%3C/svg%3E";
  return [
    "<p>This change remembers the answer for each cursor pair and asks GitHub only for what changed. It touches the sync worker, the cache and the archive listing.</p>",
    "<h3>What changed</h3>",
    "<p>The worker keeps a small map of cursor pairs, clears it when a repository is retracked, and reuses every still-valid answer on the next cycle. The archive listing asks for one page at a time.</p>",
    "<ul class=\"contains-task-list\">",
    "<li class=\"task-list-item\"><input type=\"checkbox\" checked disabled> Cache entries expire after a day.</li>",
    "<li class=\"task-list-item\"><input type=\"checkbox\" disabled> Add a metric for cache hits.</li>",
    "</ul>",
    "<h3>Cache keys</h3>",
    "<table><thead><tr><th>Account</th><th>Repository</th><th>Cursor start</th><th>Cursor end</th><th>Result count</th><th>First seen</th><th>Expires</th><th>Notes</th></tr></thead>",
    "<tbody><tr><td>acme</td><td>this-is-a-very-long-repository-name-for-testing-wide-tables</td><td>cursor-pair-alpha-0001</td><td>cursor-pair-alpha-9999</td><td>250</td><td>2025-01-01 09:00</td><td>2025-01-02 09:00</td><td>Wide row to check horizontal scrolling without widening the pane</td></tr></tbody></table>",
    "<pre><code class=\"language-rust\">fn main() {\n    let pair = (cursor, next);\n    println!(\"cached {:?}\", pair);\n}</code></pre>",
    "<blockquote><p>The retry resets the cursor only after a 502, as the existing test expects.</p></blockquote>",
    `<p><img src="${image}" alt="Request flow diagram"></p>`,
    "<details open><summary>More detail</summary><p>Nothing was pushed since the last review, so the flags are read once at startup.</p></details>",
    "<p><a class=\"user-mention\" href=\"https://github.com/ben-okafor\">@ben-okafor</a> and <span class=\"mention\">@you</span> should check this <g-emoji class=\"g-emoji\" alias=\"rocket\">\u{1F680}</g-emoji></p>",
    "<p>One last paragraph so the description is comfortably taller than the cut-off and needs a Show all button.</p>",
  ].join("");
}

function stream1195(row: Row, now: number): StreamEntry[] {
  return [
    streamComment(
      comment(
        "comment-1195-1",
        `${row.url}#issuecomment-1`,
        PEOPLE.dana,
        now - 5 * HOUR,
        "<p>This paragraph is repeated so the comment body passes the height limit and shows the Show all button.</p><p>It covers the archive listing and the way pages are requested. The cache stores the answer for each cursor pair, which is why the next sync only asks for what changed.</p><p>The archive listing still asks for every page on the first run. After that it reuses the cached answers until they expire.</p><p>Nothing else changes for pull requests that are already open.</p>",
      ),
    ),
    streamComment(
      comment(
        "comment-1195-bot",
        `${row.url}#issuecomment-bot`,
        PEOPLE.renovate,
        now - 4 * HOUR,
        "<p>Updated the dependency lock file and checked that the cache keys still match.</p>",
      ),
    ),
    streamComment(
      comment(
        "comment-1195-2",
        `${row.url}#issuecomment-2`,
        PEOPLE.chi,
        now - 2 * HOUR,
        "<p>Does this invalidate when a repository is tracked? <a href=\"https://github.com/acme/web/pull/482\">acme/web#482</a> has the same shape.</p>",
      ),
    ),
  ];
}

function detail1195(row: Row, now: number): DetailParts {
  return {
    description: longDescription(),
    threads: [],
    stream: stream1195(row, now),
    checks: [],
    events: [
      {
        kind: "committed",
        at: now - 8 * HOUR,
        actor: PEOPLE.you,
        reviewer: null,
        text: "Cache the repository list",
      },
    ],
    stats: statsFromRow(row, {
      thread_comments: 0,
      general_comments: 3,
      review_summaries: 0,
      participants: [PEOPLE.chi, PEOPLE.dana, PEOPLE.you, PEOPLE.ada],
      reviews: 1,
      threads: 0,
      threads_resolved: 0,
      oldest_open_thread_at: null,
      response_seconds: null,
      first_review_seconds: null,
      last_activity_at: now - 2 * HOUR,
    }),
  };
}

function detail101(row: Row, now: number): DetailParts {
  return {
    description: "<p>Remembers the width of each column in the list across restarts.</p>",
    threads: [],
    stream: [
      streamComment(
        comment(
          "r1",
          `${row.url}#issuecomment-1`,
          PEOPLE.ada,
          now - 20 * MINUTE,
          "<p>Nice. One nit in the test name, feel free to ignore it.</p>",
        ),
      ),
    ],
    checks: [
      checkRun(row, "test (macos)", "passed", now - 25 * MINUTE, now - 18 * MINUTE),
      checkRun(row, "test (ubuntu)", "passed", now - 25 * MINUTE, now - 17 * MINUTE),
    ],
    events: [
      {
        kind: "committed",
        at: now - 30 * MINUTE,
        actor: PEOPLE.you,
        reviewer: null,
        text: "Remember column widths",
      },
    ],
    stats: statsFromRow(row, {
      thread_comments: 0,
      general_comments: 3,
      participants: [PEOPLE.ada, PEOPLE.ben, PEOPLE.you],
      reviews: 2,
      threads: 0,
      threads_resolved: 0,
      oldest_open_thread_at: null,
      response_seconds: null,
      first_review_seconds: 4 * HOUR,
    }),
  };
}

function richDetail(row: Row, now: number): DetailParts | null {
  if (row.key.id === "PR_kwDO_mock_482") return detail482(row, now);
  if (row.key.id === "PR_kwDO_mock_97") return detail97(row, now);
  if (row.key.id === "PR_kwDO_mock_1204") return detail1204(row, now);
  if (row.key.id === "PR_kwDO_mock_1188") return detail1188(row, now);
  if (row.key.id === "PR_kwDO_mock_101") return detail101(row, now);
  if (row.key.id === "PR_kwDO_mock_1195") return detail1195(row, now);
  if (row.key.id === "PR_kwDO_mock_480") return stressDetail(row, now);
  return null;
}

function plainDetail(row: Row): DetailParts {
  return {
    description: "",
    threads: [],
    stream: [],
    checks: [],
    events: [],
    stats: statsFromRow(row, {
      thread_comments: 0,
      general_comments: 0,
      review_summaries: 0,
      participants: row.author === null ? [] : [row.author],
      reviews: 0,
      threads: 0,
      threads_resolved: 0,
      oldest_open_thread_at: null,
      response_seconds: null,
      first_review_seconds: null,
    }),
  };
}

export function buildDetail(row: Row, now: number): PullRequestDetail {
  const parts = RICH_IDS.has(row.key.id) ? richDetail(row, now) : null;
  const chosen = parts ?? plainDetail(row);
  return {
    row,
    description: chosen.description,
    threads: chosen.threads,
    stream: chosen.stream,
    checks: chosen.checks,
    events: chosen.events,
    stats: chosen.stats,
    fetched_at: now,
  };
}
