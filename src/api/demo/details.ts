import type {
  CommentDetail,
  Event,
  PullRequestDetail,
  Row,
} from "../types";
import {
  buildBaseDetail,
  computeStats,
  makeCheck,
  makeComment,
  paragraph,
  prepareRow,
  streamComment,
  type DetailParts,
} from "./detailBuilder";
import { PEOPLE } from "./people";
import { DAY, HOUR, MINUTE } from "./rows";

function addStreamComment(
  parts: DetailParts,
  row: Row,
  id: string,
  author: CommentDetail["author"],
  at: number,
  html: string,
  isNew = false,
): void {
  parts.stream = [
    ...parts.stream,
    streamComment(makeComment(id, row, author, at, html, isNew)),
  ].sort((a, b) => a.comment.at - b.comment.at);
}

function replaceThread(
  parts: DetailParts,
  id: string,
  update: (thread: DetailParts["threads"][number]) => DetailParts["threads"][number],
): void {
  parts.threads = parts.threads.map((thread) => (thread.id === id ? update(thread) : thread));
}

function longDescription(): string {
  const image =
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='360' height='90'%3E%3Crect width='360' height='90' rx='8' fill='%232a9d8f'/%3E%3Ctext x='180' y='55' text-anchor='middle' font-family='sans-serif' font-size='22' fill='white'%3EDate picker%3C/text%3E%3C/svg%3E";
  return [
    "<p>Moves the date picker to the shared form controls and adds keyboard navigation for each calendar grid.</p>",
    "<h3>What changed</h3>",
    "<p>The picker now uses the shared popover and input primitives, keeps the selected day visible while paging, and announces the current month to screen readers.</p>",
    "<ul class=\"contains-task-list\">",
    "<li class=\"task-list-item\"><input type=\"checkbox\" checked disabled> Arrow keys move between days and weeks.</li>",
    "<li class=\"task-list-item\"><input type=\"checkbox\" disabled> Add a range picker variant later.</li>",
    "</ul>",
    "<h3>Supported formats</h3>",
    "<table><thead><tr><th>Locale</th><th>Example input</th><th>Parsed value</th><th>Week starts</th><th>First day label</th><th>Last day label</th><th>Notes</th></tr></thead>",
    "<tbody><tr><td>en-AU</td><td>2025-01-02</td><td>2 January 2025</td><td>Monday</td><td>Mon</td><td>Sun</td><td>Wide row to check horizontal scrolling without widening the pane</td></tr></tbody></table>",
    "<pre><code class=\"language-ts\">const parsed = parseDate(input, locale);\nconst formatted = formatDate(parsed, locale);\ndisplay(formatted);</code></pre>",
    "<blockquote><p>The picker keeps the old value when the input cannot be parsed.</p></blockquote>",
    `<p><img src="${image}" alt="Date picker states"></p>`,
    "<details open><summary>More detail</summary><p>The calendar grid keeps focus on the selected date when the month changes.</p></details>",
    "<p><a class=\"user-mention\" href=\"https://github.com/ben-okafor\">@ben-okafor</a> and <span class=\"mention\">@you</span> checked this <g-emoji class=\"g-emoji\" alias=\"rocket\">\u{1F680}</g-emoji></p>",
    "<p>One last paragraph so the description is comfortably taller than the cut-off and needs a Show all button.</p>",
  ].join("");
}

function special482(parts: DetailParts, row: Row, now: number): DetailParts {
  parts.description =
    "<p>Caches GraphQL answers by cursor pair so a sync only asks GitHub for what changed.</p>";
  replaceThread(parts, "thread-worker", (thread) => ({
    ...thread,
    hunk:
      "     let page = client.fetch(cursor).await?;\n-    self.cursor = page.next;\n+    batch.push(page, cursor.take());\n+    self.retry.reset();",
    comments: [
      makeComment(
        "comment-worker-1",
        row,
        PEOPLE.ben,
        now - 2 * DAY,
        paragraph(
          "Could we keep the cursor in the batch and not pass it through every function? It's hard to see which call owns the page state.",
        ),
      ),
      makeComment(
        "comment-worker-2",
        row,
        PEOPLE.you,
        now - 5 * HOUR,
        "<p>Moved it into <code>Batch</code>. The retry resets it now.</p>",
      ),
      makeComment(
        "comment-retry",
        row,
        PEOPLE.ben,
        now - 4 * HOUR,
        paragraph(
          "That works for the first page, but what happens to the cursor when the batch is retried after a 502?",
        ),
        true,
      ),
    ],
  }));
  replaceThread(parts, "thread-scheduler", (thread) => ({
    ...thread,
    hunk: "+    let pause = settings.interval.max(MIN_PAUSE);",
    comments: [
      makeComment(
        "comment-interval",
        row,
        PEOPLE.chi,
        now - 6 * HOUR,
        '<p><span class="mention">@you</span> can you confirm that the interval is also used while backing off?</p>',
        true,
      ),
    ],
  }));
  replaceThread(parts, "thread-nit", (thread) => ({
    ...thread,
    hunk: "-    let cursor = page.next;\n+    let next_cursor = page.next;",
    comments: [
      makeComment(
        "comment-page",
        row,
        PEOPLE.ben,
        now - 22 * HOUR,
        paragraph("Small nit: rename cursor to next_cursor."),
      ),
    ],
  }));
  addStreamComment(
    parts,
    row,
    "comment-482-general",
    PEOPLE.chi,
    now - DAY,
    paragraph("Tried it on the big account, down from 14 requests to 3."),
  );

  const checkNames = [
    "test (macos)",
    "test (ubuntu)",
    "test (windows)",
    "lint",
    "typecheck",
    "clippy",
    "rustfmt",
    "build",
    "docs",
    "e2e",
    "integration (postgres)",
    "integration (redis)",
  ];
  parts.checks = checkNames.map((name, index) =>
    makeCheck(
      row,
      name,
      "CI",
      "passed",
      now - 30 * MINUTE - index * MINUTE,
      now - 20 * MINUTE - index * MINUTE,
    ),
  );

  const requests: Event[] = row.reviewers.map((reviewer) => ({
    kind: "review_requested",
    at: row.opened_at,
    actor: PEOPLE.you,
    reviewer: reviewer.reviewer,
    text: null,
  }));
  const commits: Event[] = [
    { at: now - 7 * HOUR, actor: PEOPLE.you, text: "Keep the cursor in the batch" },
    { at: now - 6.5 * HOUR, actor: PEOPLE.you, text: "Move the cursor into Batch" },
    { at: now - 5.5 * HOUR, actor: PEOPLE.ada, text: "Add cache key regression test" },
    { at: now - 4.8 * HOUR, actor: PEOPLE.emeka, text: "Log cache hits in the worker" },
    { at: now - 4.2 * HOUR, actor: PEOPLE.dana, text: "Document the cache keys" },
  ].map((commit) => ({
    kind: "committed" as const,
    at: commit.at,
    actor: commit.actor,
    reviewer: null,
    text: commit.text,
  }));
  parts.events = [...requests, ...commits].sort((a, b) => a.at - b.at);
  return parts;
}

function special97(parts: DetailParts): DetailParts {
  parts.description = "<p>Shows the time the last build finished in the dashboard footer.</p>";
  replaceThread(parts, "thread-footer", (thread) => ({
    ...thread,
    hunk: "-    const stamp = formatLocal(built);\n+    const stamp = formatUtc(built);",
  }));
  return parts;
}

function special101(parts: DetailParts): DetailParts {
  parts.description = "<p>Remembers the width of each column in the list across restarts.</p>";
  return parts;
}

function special1204(parts: DetailParts, row: Row, now: number): DetailParts {
  parts.description =
    "<p>Retries failed webhook deliveries with a pause that grows after each attempt.</p>";
  replaceThread(parts, "thread-open-1", (thread) => ({
    ...thread,
    path: "src/webhooks/retry.rs",
    line: 64,
    hunk: "+    let pause = base * 2u64.pow(attempt).min(MAX_PAUSE);",
    comments: [
      makeComment(
        "comment-retry-cap",
        row,
        PEOPLE.ada,
        now - 4 * HOUR,
        paragraph("Should the cap apply to the first attempt too?"),
      ),
    ],
  }));
  return parts;
}

function special1188(parts: DetailParts, row: Row, now: number): DetailParts {
  parts.description = "<p>Reads feature flags before validating config so a typo fails loudly.</p>";
  parts.stream = parts.stream.map((entry) => {
    if (entry.kind !== "review" || entry.review !== "changes_requested") return entry;
    if (entry.comment.author?.login !== "farah-h") return entry;
    return {
      ...entry,
      comment: {
        ...entry.comment,
        html: "<p>The flags are read before the config is validated, so a typo turns everything off. Nothing was pushed since.</p>",
      },
    };
  });
  replaceThread(parts, "thread-open-1", (thread) => ({
    ...thread,
    path: "src/config/flags.rs",
    line: 22,
    hunk: "+    let flags = Flags::from_env()?;",
    comments: [
      makeComment(
        "comment-flags-1",
        row,
        PEOPLE.farah,
        now - 2 * HOUR,
        paragraph(
          "The flags are read before the config is validated, so a typo turns everything off.",
        ),
      ),
    ],
  }));
  return parts;
}

function special455(parts: DetailParts, row: Row): DetailParts {
  parts.description = longDescription();
  addStreamComment(
    parts,
    row,
    "comment-455-long",
    PEOPLE.dana,
    row.updated_at - 4 * HOUR,
    "<p>This paragraph is repeated so the comment body passes the height limit and shows the Show all button.</p><p>It covers keyboard navigation and the way the calendar grid is built. The picker stores the selected date in the shared form state, which is why the next render keeps the same day.</p><p>The grid still rebuilds every month on the first pass. After that it reuses the rendered cells until the locale changes.</p><p>Nothing else changes for the other form controls.</p>",
  );
  addStreamComment(
    parts,
    row,
    "comment-455-bot",
    PEOPLE.renovate,
    row.updated_at - 2 * HOUR,
    "<p>Updated the lock file and checked that the date utilities still match.</p>",
  );
  return parts;
}

function specialDetail(row: Row, parts: DetailParts, now: number): DetailParts {
  switch (row.key.id) {
    case "PR_kwDO_mock_482":
      return special482(parts, row, now);
    case "PR_kwDO_mock_97":
      return special97(parts);
    case "PR_kwDO_mock_101":
      return special101(parts);
    case "PR_kwDO_mock_1204":
      return special1204(parts, row, now);
    case "PR_kwDO_mock_1188":
      return special1188(parts, row, now);
    case "PR_kwDO_mock_455":
      return special455(parts, row);
    default:
      return parts;
  }
}

export function buildDetail(row: Row, now: number): PullRequestDetail {
  const prepared = prepareRow(row);
  const base = buildBaseDetail(prepared, now);
  const parts = specialDetail(prepared, base, now);
  const stats = computeStats(prepared, parts);
  return {
    row: prepared,
    description: parts.description,
    threads: parts.threads,
    stream: parts.stream,
    checks: parts.checks,
    events: parts.events,
    stats,
    fetched_at: now,
  };
}
