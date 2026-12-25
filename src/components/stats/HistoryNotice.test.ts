import { mount } from "@vue/test-utils";
import { defineComponent, h } from "vue";
import { createMemoryHistory, createRouter } from "vue-router";
import { describe, expect, it } from "vitest";

import type { HistoryStatus, WorkSpan } from "@/api/types";
import { DAY, formatDay, nowSeconds } from "@/lib/format";
import { workSpan } from "@/lib/workSpan";
import HistoryNotice from "./HistoryNotice.vue";

const NOW = Math.floor(new Date(2026, 11, 24, 12, 0).getTime() / 1000);
const SPAN: WorkSpan = workSpan("month", NOW);

function status(overrides: Partial<HistoryStatus> = {}): HistoryStatus {
  return {
    account_id: 1,
    known_since: null,
    refreshed_at: null,
    progress: null,
    problem: null,
    ...overrides,
  };
}

const Empty = defineComponent({ render: () => h("div") });

async function mountNotice(
  statuses: HistoryStatus[],
  options: {
    accountId?: number | null;
    hasNumbers?: boolean;
    suppressProblem?: boolean;
  } = {},
) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: Empty },
      { path: "/settings/accounts", component: Empty },
    ],
  });
  await router.push("/");
  await router.isReady();
  return mount(HistoryNotice, {
    props: {
      statuses,
      accountId: options.accountId === undefined ? null : options.accountId,
      span: SPAN,
      hasNumbers: options.hasNumbers ?? true,
      suppressProblem: options.suppressProblem ?? false,
    },
    global: { plugins: [router] },
  });
}

describe("HistoryNotice", () => {
  it("shows loading progress and adds accounts up", async () => {
    const wrapper = await mountNotice([
      status({ account_id: 1, progress: { done: 120, total: 525 } }),
      status({ account_id: 2, progress: { done: 30, total: 75 } }),
    ]);
    expect(wrapper.text()).toContain("Loading your past pull requests: 150 of 600");
    const progress = wrapper.getComponent({ name: "PRismProgress" });
    expect(progress.props("value")).toBe(150);
    expect(progress.props("max")).toBe(600);
  });

  it("says it is looking while the total is still 0", async () => {
    const wrapper = await mountNotice([
      status({ progress: { done: 0, total: 0 } }),
    ]);
    expect(wrapper.text()).toContain("Looking for your past pull requests");
  });

  it("keeps the progress until the time before is there too", async () => {
    const covered = await mountNotice([
      status({ known_since: SPAN.edges[0], progress: { done: 30, total: 50 } }),
    ]);
    expect(covered.text()).toContain("Loading your past pull requests: 30 of 50");

    const compared = await mountNotice([
      status({ known_since: SPAN.previous_from, progress: { done: 10, total: 50 } }),
    ]);
    expect(compared.text()).toBe("");
  });

  it("shows a failed load with Try again, unless a banner is above", async () => {
    const wrapper = await mountNotice([
      status({ problem: "offline" }),
    ]);
    expect(wrapper.text()).toContain("You're offline");
    const button = wrapper.findAll("button").find((item) => item.text() === "Try again");
    expect(button).toBeDefined();
    await button?.trigger("click");
    expect(wrapper.emitted("retry")).toHaveLength(1);

    const suppressed = await mountNotice([status({ problem: "offline", known_since: 0 })], {
      suppressProblem: true,
    });
    expect(suppressed.text()).toBe("");
  });

  it("still says that some are missing with a banner above", async () => {
    const wrapper = await mountNotice([status({ problem: "signed_out" })], {
      suppressProblem: true,
    });
    expect(wrapper.text()).toBe("Some of your past pull requests are missing.");
    expect(wrapper.findAll("a, button")).toHaveLength(0);

    const nothing = await mountNotice([status({ problem: "signed_out" })], {
      suppressProblem: true,
      hasNumbers: false,
    });
    expect(nothing.text()).toBe("");
  });

  it("says from when on none are missing", async () => {
    const known_since = nowSeconds() - DAY;
    const wrapper = await mountNotice([status({ problem: "offline", known_since })]);
    expect(wrapper.text()).toContain(
      `You're offline, so some of your pull requests from before ${formatDay(known_since)} are missing.`,
    );
  });

  it("links to the accounts settings when signed out", async () => {
    const wrapper = await mountNotice([status({ problem: "signed_out" })]);
    const link = wrapper.findAll("a").find((item) => item.text() === "Sign in again");
    expect(link?.attributes("href")).toBe("/settings/accounts");
  });

  it.each([
    ["offline", "You're offline, so"],
    ["outage", "GitHub has a problem, so"],
    ["rate_limited", "GitHub is limiting requests for a while, so"],
    ["signed_out", "GitHub doesn't accept your sign-in any more, so"],
    ["keychain", "PRism can't read its saved sign-ins, so"],
    ["unexpected", "Something went wrong, so"],
  ] as const)("gives the reason for %s", async (problem, words) => {
    const wrapper = await mountNotice([status({ problem })]);
    expect(wrapper.text()).toContain(words);
  });

  it.each([
    ["everything is known", 0, true, "so these numbers may be out of date."],
    ["a part is known", null, true, "so some of your past pull requests are missing."],
    ["nothing is known", null, false, "so your past pull requests couldn't be loaded."],
  ] as const)("says what a problem means when %s", async (_, known_since, hasNumbers, words) => {
    const wrapper = await mountNotice([status({ problem: "offline", known_since })], {
      hasNumbers,
    });
    expect(wrapper.text()).toContain(words);
  });

  it("keeps showing loading while an old problem is still there", async () => {
    const wrapper = await mountNotice([
      status({ problem: "offline", progress: { done: 5, total: 20 } }),
    ]);
    expect(wrapper.text()).toContain("Loading your past pull requests: 5 of 20");
    expect(wrapper.text()).not.toContain("You're offline");
  });

  it("only looks at the chosen account", async () => {
    const wrapper = await mountNotice(
      [
        status({ account_id: 1, known_since: 0 }),
        status({ account_id: 2, progress: { done: 1, total: 2 } }),
      ],
      { accountId: 1 },
    );
    expect(wrapper.text()).toBe("");
    const other = await mountNotice(
      [
        status({ account_id: 1, known_since: 0 }),
        status({ account_id: 2, progress: { done: 1, total: 2 } }),
      ],
      { accountId: 2 },
    );
    expect(other.text()).toContain("Loading your past pull requests: 1 of 2");
  });
});
