import type {
  CheckRun,
  CommentDetail,
  Event,
  PullRequestDetail,
  Row,
  StreamEntry,
  ThreadDetail,
} from "../types";
import { PEOPLE } from "./people";
import { DAY, HOUR, MINUTE } from "./rows";

type DetailParts = Pick<
  PullRequestDetail,
  "description" | "threads" | "stream" | "checks" | "events" | "stats"
>;

const AUTHORS = [PEOPLE.ben, PEOPLE.chi, PEOPLE.dana, PEOPLE.emeka, PEOPLE.farah, PEOPLE.you];

function comment(
  id: string,
  row: Row,
  author: CommentDetail["author"],
  at: number,
  html: string,
): CommentDetail {
  return { id, url: `${row.url}#${id}`, author, at, html, is_new: false };
}

function buildThreads(row: Row, now: number): ThreadDetail[] {
  const threads: ThreadDetail[] = [];
  for (let index = 0; index < 100; index += 1) {
    const comments: CommentDetail[] = [];
    for (let inner = 0; inner < 3; inner += 1) {
      const author = AUTHORS[(index + inner) % AUTHORS.length] ?? PEOPLE.ben;
      comments.push(
        comment(
          `t${index}-c${inner}`,
          row,
          author,
          now - (index * 3 + inner) * MINUTE,
          `<p>Thread ${index + 1} comment ${inner + 1}. <code>value_${index}</code> should keep the same shape.</p>`,
        ),
      );
    }
    threads.push({
      id: `stress-thread-${index}`,
      url: `${row.url}#discussion_r${index}`,
      path: `src/modules/module-${index}.ts`,
      line: index + 1,
      state: index % 5 === 0 ? "resolved" : "open",
      is_outdated: false,
      resolved_by: index % 5 === 0 ? PEOPLE.you : null,
      ask: null,
      hunk: `+const value_${index} = load(${index});\n-print(value_${index});`,
      comments,
    });
  }
  return threads;
}

function buildStream(row: Row, now: number): StreamEntry[] {
  const stream: StreamEntry[] = [];
  for (let index = 0; index < 300; index += 1) {
    const author = AUTHORS[index % AUTHORS.length] ?? PEOPLE.ben;
    stream.push({
      kind: "comment",
      review: null,
      comment: comment(
        `stream-${index}`,
        row,
        author,
        now - (index + 1) * MINUTE,
        `<p>Comment ${index + 1} on the discussion. This stays short so the pane does not grow tall.</p>`,
      ),
    });
  }
  return stream;
}

function buildChecks(row: Row, now: number): CheckRun[] {
  const outcomes: CheckRun["outcome"][] = ["failed", "running", "passed", "passed", "passed"];
  return outcomes.map((outcome, index) => ({
    name: `job ${index + 1}`,
    workflow: "CI",
    outcome,
    started_at: now - 10 * MINUTE,
    finished_at: outcome === "running" ? null : now - (4 - index) * MINUTE,
    url: `${row.url}/checks`,
  }));
}

function buildEvents(now: number): Event[] {
  const events: Event[] = [];
  for (let index = 0; index < 20; index += 1) {
    events.push({
      kind: "committed",
      at: now - (index + 1) * HOUR,
      actor: index % 2 === 0 ? PEOPLE.you : PEOPLE.ada,
      reviewer: null,
      text: `Stress commit ${index + 1}`,
    });
  }
  return events;
}

export function stressDetail(row: Row, now: number): DetailParts {
  return {
    description: "<p>A stress test pull request with a hundred threads and three hundred comments.</p>",
    threads: buildThreads(row, now),
    stream: buildStream(row, now),
    checks: buildChecks(row, now),
    events: buildEvents(now),
    stats: {
      thread_comments: 300,
      general_comments: 300,
      review_summaries: 0,
      participants: AUTHORS.slice(0, 6),
      reviews: 5,
      threads: 100,
      threads_resolved: 20,
      oldest_open_thread_at: now - 3 * DAY,
      response_seconds: 2 * HOUR,
      first_review_seconds: 5 * HOUR,
      last_activity_at: now - HOUR,
    },
  };
}
