import { defineComponent, h, nextTick } from "vue";
import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { vi } from "vitest";

import type {
  CheckRun,
  CommentDetail,
  Event,
  PullRequestDetail,
  PullRequestKey,
  Row,
  Stats,
  ThreadDetail,
} from "@/api/types";
import { makeTestAsk, makeTestPerson, makeTestRow } from "@/lib/testFixtures";
import PullRequestPane from "./PullRequestPane.vue";

const Empty = defineComponent({ render: () => h("div") });
const KEY: PullRequestKey = { account_id: 1, id: "PR_1" };
const NOW = Math.floor(Date.now() / 1000) - 60;

function makeComment(overrides: Partial<CommentDetail> = {}): CommentDetail {
  return {
    id: "c1",
    url: "https://github.com/acme/web/pull/1#c1",
    author: makeTestPerson("ben-okafor"),
    at: NOW - 3600,
    html: "<p>Hello</p>",
    is_new: false,
    ...overrides,
  };
}

function makeThread(overrides: Partial<ThreadDetail> = {}): ThreadDetail {
  return {
    id: "t1",
    url: "https://github.com/acme/web/pull/1#t1",
    path: "src/worker.ts",
    line: 12,
    state: "open",
    is_outdated: false,
    resolved_by: null,
    ask: null,
    hunk: "+const x = 1;",
    comments: [makeComment()],
    ...overrides,
  };
}

function makeCheck(overrides: Partial<CheckRun> = {}): CheckRun {
  return {
    name: "test",
    workflow: "CI",
    outcome: "passed",
    started_at: NOW - 600,
    finished_at: NOW - 240,
    url: "https://github.com/acme/web/pull/1/checks",
    ...overrides,
  };
}

function makeEvent(overrides: Partial<Event> = {}): Event {
  return {
    kind: "committed",
    at: NOW - 3600,
    actor: makeTestPerson("ada"),
    reviewer: null,
    text: "A commit",
    ...overrides,
  };
}

function makeStats(overrides: Partial<Stats> = {}): Stats {
  return {
    thread_comments: 21,
    general_comments: 9,
    review_summaries: 4,
    bot_comments: 0,
    participants: [
      makeTestPerson("ben-okafor"),
      makeTestPerson("chi"),
      makeTestPerson("you"),
      makeTestPerson("ada"),
      makeTestPerson("dana-k"),
      makeTestPerson("emeka"),
    ],
    reviews: 5,
    approvals: 2,
    change_requests: 1,
    threads: 12,
    threads_resolved: 7,
    oldest_open_thread_at: NOW - 2 * 86_400 - 4 * 3600,
    response_seconds: 3 * 3600,
    first_review_seconds: 19 * 3600,
    first_review_by: makeTestPerson("chi"),
    last_comment_at: NOW - 4 * 3600,
    ...overrides,
  };
}

function makeRow(overrides: Partial<Row> = {}): Row {
  return makeTestRow({
    key: KEY,
    owner: "acme",
    repo: "web",
    number: 482,
    title: "Cache GraphQL answers by cursor pair",
    author: makeTestPerson("you"),
    status: "changes_requested",
    status_since: NOW - 4 * 3600,
    additions: 847,
    deletions: 203,
    changed_files: 12,
    head_branch: "perf/cache-pairs",
    base_branch: "main",
    labels: [{ name: "performance", color: "a371f7" }],
    ...overrides,
  });
}

function makeDetail(row: Row, overrides: Partial<PullRequestDetail> = {}): PullRequestDetail {
  return {
    row,
    description: "",
    threads: [],
    stream: [],
    checks: [],
    events: [],
    stats: makeStats(),
    fetched_at: NOW,
    ...overrides,
  };
}

function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  let reject: (reason: unknown) => void = () => undefined;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

async function settle(): Promise<void> {
  await flushPromises();
  await nextTick();
  await flushPromises();
  await nextTick();
}

const mounted: VueWrapper[] = [];

async function mountPane(options: {
  row?: Row | null;
  ask?: string | null;
  key?: PullRequestKey;
  path?: string;
} = {}) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: "/", component: Empty }],
  });
  const key = options.key ?? KEY;
  await router.push(options.path ?? `/?pr=${key.account_id}:${key.id}`);
  await router.isReady();
  const wrapper = mount(PullRequestPane, {
    props: {
      pullRequest: key,
      ask: options.ask ?? null,
      row: options.row === undefined ? makeRow() : options.row,
    },
    global: { plugins: [pinia, router] },
  });
  mounted.push(wrapper);
  return { wrapper, router, pinia };
}

function buttonWithText(wrapper: VueWrapper, text: string) {
  const button = wrapper.findAll("button").find((item) => item.text().includes(text));
  if (button === undefined) throw new Error(`no button with text ${text}`);
  return button;
}

function expectScrollToSpy(): ReturnType<typeof vi.fn> {
  const spy = vi.fn();
  Object.defineProperty(HTMLElement.prototype, "scrollTo", {
    configurable: true,
    writable: true,
    value: spy,
  });
  return spy;
}

export {
  KEY,
  NOW,
  buttonWithText,
  deferred,
  expectScrollToSpy,
  makeCheck,
  makeComment,
  makeDetail,
  makeEvent,
  makeRow,
  makeStats,
  makeTestAsk,
  makeTestPerson,
  makeThread,
  mountPane,
  mounted,
  settle,
};
