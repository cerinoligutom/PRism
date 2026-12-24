import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { Row } from "@/api/types";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { makeTestAsk, makeTestPerson, makeTestRow, makeTestWaiting } from "@/lib/testFixtures";
import InboxRow from "./InboxRow.vue";

const NOW = 1_000_000;

function replyAsk(key: string, path = "src/worker.rs") {
  return makeTestAsk({
    key,
    kind: "reply",
    person: makeTestPerson("ben-okafor"),
    at: NOW - 4 * 3600,
    thread: "t1",
    comment: "c1",
    path,
    line: 12,
    excerpt: "Can you check this?",
    url: `https://github.com/acme/web/pull/482#ask-${key}`,
  });
}

function sampleRow(overrides: Partial<Row> = {}): Row {
  return makeTestRow({
    key: { account_id: 1, id: "PR_1" },
    owner: "acme",
    repo: "web",
    number: 482,
    title: "Cache GraphQL answers by cursor pair",
    author: makeTestPerson("you"),
    is_new: true,
    status: "changes_requested",
    status_since: NOW - 4 * 3600,
    updated_at: NOW - 4 * 3600,
    opened_at: NOW - 3 * 86_400,
    url: "https://github.com/acme/web/pull/482",
    additions: 847,
    deletions: 203,
    head_branch: "perf/cache-pairs",
    base_branch: "main",
    labels: [{ name: "performance", color: "a371f7" }],
    threads: { needs_you: 2, open: 3, resolved: 7 },
    reviewers: [
      {
        reviewer: { kind: "person", name: "ben-okafor", avatar_url: null },
        is_you: false,
        progress: "changes_requested",
        at: NOW - 4 * 3600,
      },
    ],
    checks: { state: "passed", total: 12, passed: 12, failed: 0, running: 0 },
    asks: [replyAsk("a1"), replyAsk("a2"), replyAsk("a3")],
    ...overrides,
  });
}

function mountRow(row = sampleRow(), compact = false, open = false) {
  return mount(InboxRow, {
    props: { row, now: NOW, compact, open },
  });
}

describe("InboxRow", () => {
  it("shows the title, labels, meta and stats", () => {
    const wrapper = mountRow();
    const title = wrapper.get("[data-row-title]");
    expect(title.text()).toBe("Cache GraphQL answers by cursor pair");
    expect(title.attributes("href")).toBe("https://github.com/acme/web/pull/482");
    expect(title.attributes("aria-label")).toBe(
      "Cache GraphQL answers by cursor pair, new",
    );
    expect(wrapper.text()).toContain("performance");
    expect(wrapper.get(".row__meta").text()).toContain("acme/web");
    expect(wrapper.get(".row__meta").text()).toContain("#482");
    expect(wrapper.get(".row__meta").text()).toContain("you");
    expect(wrapper.get(".row__meta").text()).toContain("+847");
    expect(wrapper.get(".row__meta").text()).toContain("-203");
    expect(wrapper.get(".row__stats").text()).toContain("5 open");
    expect(wrapper.get(".row__stats").text()).toContain("Changes requested");
    expect(wrapper.findAll('[role="img"]').map((item) => item.attributes("aria-label"))).toContain(
      "Reviewers: ben-okafor changes requested",
    );
    expect(wrapper.findAll('[role="img"]').map((item) => item.attributes("aria-label"))).toContain(
      "Checks passed: 12 of 12",
    );
  });

  it("shows the first two asks and an N more button, or one when compact", async () => {
    const comfortable = mountRow();
    expect(comfortable.findAll("button.ask:not(.ask__more)")).toHaveLength(2);
    expect(comfortable.get("button.ask__more").text()).toBe("1 more");

    const compact = mountRow(sampleRow(), true);
    expect(compact.findAll("button.ask:not(.ask__more)")).toHaveLength(1);
    expect(compact.get("button.ask__more").text()).toBe("2 more");

    await compact.get("button.ask__more").trigger("click");
    expect(compact.emitted("open")?.[0]).toEqual([{ account_id: 1, id: "PR_1" }]);
  });

  it("opens the row, opens an ask at that ask and opens GitHub with a chord", async () => {
    const wrapper = mountRow();
    await wrapper.get("[data-row-title]").trigger("click");
    expect(wrapper.emitted("open")?.[0]).toEqual([{ account_id: 1, id: "PR_1" }]);

    const ask = wrapper.findAll("button.ask:not(.ask__more)")[0];
    await ask?.trigger("click");
    expect(wrapper.emitted("open-ask")?.[0]).toEqual([
      { account_id: 1, id: "PR_1" },
      "a1",
    ]);
    expect(wrapper.emitted("open-ask")?.length).toBe(1);

    await ask?.trigger("click", { metaKey: true });
    expect(wrapper.emitted("open-github")?.[0]).toEqual([
      "https://github.com/acme/web/pull/482#ask-a1",
    ]);

    await wrapper.get("[data-row-title]").trigger("click", { ctrlKey: true });
    expect(wrapper.emitted("open-github")?.[1]).toEqual([
      "https://github.com/acme/web/pull/482",
    ]);

    await wrapper.get("article").trigger("auxclick", { button: 1 });
    expect(wrapper.emitted("open-github")?.length).toBeGreaterThanOrEqual(2);
  });

  it("shows what it waits for when there are no asks", () => {
    const wrapper = mountRow(
      sampleRow({
        asks: [],
        waiting: [
          makeTestWaiting({
            kind: "review",
            since: NOW - 86_400,
            reviewers: [{ kind: "person", name: "emeka", avatar_url: null }],
          }),
        ],
      }),
    );
    expect(wrapper.text()).toContain("Waiting for emeka, asked 1d ago");
    expect(wrapper.find("button.ask").exists()).toBe(false);
  });

  it("shows the waiting section explanation when nothing is waiting", () => {
    const wrapper = mountRow(
      sampleRow({ asks: [], waiting: [], section: "waiting", is_new: false }),
    );
    expect(wrapper.text()).toContain(
      "GitHub is still working out whether it can be merged",
    );
  });

  it("offers GitHub and Archive on hover or focus without mounting tooltips first", async () => {
    const wrapper = mountRow();
    expect(wrapper.find('button[aria-label="Open on GitHub"]').exists()).toBe(false);
    expect(wrapper.find('button[aria-label="Archive"]').exists()).toBe(false);
    expect(wrapper.findAllComponents(PRismTooltip)).toHaveLength(0);

    await wrapper.get("article").trigger("mouseenter");
    expect(wrapper.find('button[aria-label="Open on GitHub"]').exists()).toBe(true);
    expect(wrapper.find('button[aria-label="Archive"]').exists()).toBe(true);
    expect(wrapper.findAllComponents(PRismTooltip).length).toBeGreaterThan(0);

    await wrapper.get('button[aria-label="Open on GitHub"]').trigger("click");
    expect(wrapper.emitted("open-github")?.[0]).toEqual([
      "https://github.com/acme/web/pull/482",
    ]);
    await wrapper.get('button[aria-label="Archive"]').trigger("click");
    expect(wrapper.emitted("archive")?.[0]).toEqual([{ account_id: 1, id: "PR_1" }]);

    await wrapper.get("article").trigger("mouseleave");
    expect(wrapper.find('button[aria-label="Archive"]').exists()).toBe(false);

    await wrapper.get("[data-row-title]").trigger("focusin");
    expect(wrapper.find('button[aria-label="Archive"]').exists()).toBe(true);
  });
});
