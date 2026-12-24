import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { Row } from "@/api/types";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatExactTime } from "@/lib/format";
import { unravelUrl } from "@/lib/links";
import { makeTestAsk, makeTestPerson, makeTestRow, makeTestWaiting } from "@/lib/testFixtures";
import InboxRow from "./InboxRow.vue";

const NOW = 1_000_000;
const DAY = 86_400;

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

const LABELS = [
  "performance",
  "frontend",
  "backend",
  "docs",
  "dependencies",
  "security",
  "tests",
].map((name, index) => ({ name, color: `a371f${index}` }));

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
    opened_at: NOW - 3 * DAY,
    url: "https://github.com/acme/web/pull/482",
    additions: 847,
    deletions: 203,
    head_branch: "perf/cache-pairs",
    base_branch: "main",
    labels: [LABELS[0] ?? { name: "performance", color: "a371f7" }],
    threads: { needs_you: 2, open: 3, resolved: 7 },
    reviewers: [
      {
        reviewer: { kind: "person", name: "ben-okafor", avatar_url: null },
        is_you: false,
        progress: "changes_requested",
        at: NOW - 4 * 3600,
      },
      {
        reviewer: { kind: "person", name: "ada", avatar_url: null },
        is_you: false,
        progress: "approved",
        at: NOW - 3 * 3600,
      },
    ],
    checks: { state: "passed", total: 12, passed: 12, failed: 0, running: 0 },
    asks: [replyAsk("a1"), replyAsk("a2"), replyAsk("a3")],
    ...overrides,
  });
}

function mountRow(
  row = sampleRow(),
  options: { compact?: boolean; open?: boolean; archived?: boolean } = {},
) {
  return mount(InboxRow, {
    props: {
      row,
      now: NOW,
      compact: options.compact ?? false,
      open: options.open ?? false,
      archived: options.archived ?? false,
    },
  });
}

describe("InboxRow", () => {
  it("shows the title, labels, meta, gaps and stats", () => {
    const wrapper = mountRow();
    const title = wrapper.get("[data-row-title]");
    expect(title.text()).toBe("Cache GraphQL answers by cursor pair");
    expect(title.attributes("href")).toBe("https://github.com/acme/web/pull/482");
    expect(title.attributes("aria-label")).toBe(
      "Cache GraphQL answers by cursor pair, new",
    );
    expect(wrapper.text()).toContain("performance");
    const meta = wrapper.get(".row__meta").text();
    expect(meta).toContain("acme/web");
    expect(meta).toContain("#482");
    expect(meta).toContain("you");
    expect(meta).toContain("+847 -203");
    expect(wrapper.get(".row__stats").text()).toContain("5 open");
    expect(wrapper.get(".row__stats").text()).toContain("Changes requested");
    expect(
      wrapper.findAll('[role="img"]').map((item) => item.attributes("aria-label")),
    ).toContain("Reviewers: ben-okafor changes requested, ada approved");
    expect(
      wrapper.findAll('[role="img"]').map((item) => item.attributes("aria-label")),
    ).toContain("Checks passed: 12 of 12");
    const article = wrapper.get("article");
    expect(article.attributes("data-row-key")).toBe("1:PR_1");
    expect(article.attributes("data-row-url")).toBe("https://github.com/acme/web/pull/482");
    expect(article.attributes("data-row-unravel")).toBeUndefined();
    expect(article.attributes("data-row-done-ask")).toBeUndefined();
  });

  it("adds commas to large change counts", () => {
    const wrapper = mountRow(sampleRow({ additions: 1290, deletions: 1022 }));
    expect(wrapper.get(".row__meta").text()).toContain("+1,290 -1,022");
  });

  it("renders code spans in the title and keeps the aria-label plain", () => {
    const wrapper = mountRow(
      sampleRow({ title: "Fix `parseConfig` for empty files" }),
    );
    const title = wrapper.get("[data-row-title]");
    expect(title.text()).toBe("Fix parseConfig for empty files");
    expect(title.get("code").text()).toBe("parseConfig");
    expect(title.attributes("aria-label")).toBe("Fix parseConfig for empty files, new");
  });

  it("shows the first two asks and an N more button, or one inline when compact", async () => {
    const comfortable = mountRow();
    expect(comfortable.findAll("button.ask:not(.ask__more)")).toHaveLength(2);
    expect(comfortable.get("button.ask__more").text()).toBe("1 more");

    const compact = mountRow(sampleRow(), { compact: true });
    expect(compact.findAll("button.ask:not(.ask__more)")).toHaveLength(1);
    expect(compact.find("button.ask__more").exists()).toBe(false);
    expect(compact.get("button.ask__more-inline").text()).toBe("2 more");
    expect(compact.get(".row__asks").classes()).toContain("row__asks--compact");

    await compact.get("button.ask__more-inline").trigger("click");
    expect(compact.emitted("open")?.[0]).toEqual([{ account_id: 1, id: "PR_1" }]);
  });

  it("opens the row, opens an ask at that ask and opens URLs with a chord", async () => {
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
    expect(wrapper.emitted("open-url")?.[0]).toEqual([
      "https://github.com/acme/web/pull/482#ask-a1",
    ]);

    await wrapper.get("[data-row-title]").trigger("click", { ctrlKey: true });
    expect(wrapper.emitted("open-url")?.[1]).toEqual([
      "https://github.com/acme/web/pull/482",
    ]);

    await wrapper.get("article").trigger("auxclick", { button: 1 });
    expect(wrapper.emitted("open-url")?.length).toBeGreaterThanOrEqual(2);
  });

  it("renders every label whole without a +N badge and uses a first-line guard", () => {
    const wrapper = mountRow(sampleRow({ labels: LABELS }));
    expect(wrapper.findAll(".label").map((item) => item.text())).toEqual(
      LABELS.map((label) => label.name),
    );
    expect(wrapper.find(".row__labels__guard").exists()).toBe(true);
    expect(wrapper.find(".row__more").exists()).toBe(false);
    expect(wrapper.find(".row__labels").text()).not.toContain("+");
  });

  it("gives each metadata part its own dot and keeps whole parts in a wrapping box", () => {
    const wrapper = mountRow();
    const parts = wrapper.findAll(".row__meta__part");
    expect(parts).toHaveLength(4);
    expect(wrapper.get(".row__meta__repo").text()).toContain("acme/web");
    expect(wrapper.get(".row__meta__repo").text()).toContain("#482");
    expect(wrapper.get(".row__meta__author").text()).toContain("you");
    expect(wrapper.get(".row__meta__opened").text()).toContain("opened 3d ago");
    expect(wrapper.get(".row__meta__size").text()).toContain("+847 -203");
    for (const selector of [".row__meta__author", ".row__meta__opened", ".row__meta__size"]) {
      expect(wrapper.get(selector).text().trim().startsWith("\u00b7")).toBe(true);
    }
    expect(wrapper.get(".row__meta__repo").text().trim().startsWith("\u00b7")).toBe(false);
    expect(wrapper.find(".row__meta__parts").exists()).toBe(true);
  });

  it("hides empty reviewers and checks in compact stats but keeps them as wide columns", () => {
    const wrapper = mountRow(
      sampleRow({
        threads: { needs_you: 0, open: 1, resolved: 0 },
        reviewers: [],
        checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
      }),
    );
    expect(wrapper.get(".compact-stats").findAll(".none")).toHaveLength(0);
    expect(wrapper.get(".row__stats").findAll(".none")).toHaveLength(2);

    const empty = mountRow(
      sampleRow({
        threads: { needs_you: 0, open: 0, resolved: 0 },
        reviewers: [],
        checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
      }),
    );
    expect(empty.find(".compact-stats").exists()).toBe(false);
    expect(empty.get(".row__stats").findAll(".none")).toHaveLength(3);
  });

  it("shows what it waits for when there are no asks", () => {
    const wrapper = mountRow(
      sampleRow({
        asks: [],
        waiting: [
          makeTestWaiting({
            kind: "review",
            since: NOW - DAY,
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

  it("mounts row tooltips only on hover or focus and fills them with detail", async () => {
    const wrapper = mountRow();
    expect(wrapper.find('button[aria-label="Open on GitHub"]').exists()).toBe(false);
    const inactiveTooltips = wrapper.findAllComponents(PRismTooltip);
    expect(inactiveTooltips.length).toBeGreaterThan(0);
    expect(inactiveTooltips.every((item) => item.props("disabled") === true)).toBe(true);

    await wrapper.get("article").trigger("mouseenter");
    const buttons = wrapper.findAll(".row__action");
    expect(buttons.map((button) => button.attributes("aria-label"))).toEqual([
      "Open on Unravel",
      "Open on GitHub",
      "Archive",
    ]);
    const texts = wrapper
      .findAllComponents(PRismTooltip)
      .filter((item) => item.props("disabled") === false)
      .map((item) => item.props("text"));
    expect(texts).toContain("Open on Unravel");
    expect(texts).toContain("Open on GitHub");
    expect(texts).toContain("Archive");
    expect(texts).toContain("2 need you, 3 open, 7 resolved");
    expect(texts).toContain("ben-okafor requested changes\nada approved");
    expect(texts).toContain("12 of 12 passed");
    expect(texts).toContain(formatExactTime(NOW - 3 * DAY));
    expect(texts).toContain(formatExactTime(NOW - 4 * 3600));
    expect(texts).toContain("src/worker.rs:12");

    await wrapper.get('button[aria-label="Open on Unravel"]').trigger("click");
    expect(wrapper.emitted("open-url")?.[0]).toEqual([unravelUrl(sampleRow())]);
    await wrapper.get('button[aria-label="Open on GitHub"]').trigger("click");
    expect(wrapper.emitted("open-url")?.[1]).toEqual([
      "https://github.com/acme/web/pull/482",
    ]);
    await wrapper.get('button[aria-label="Archive"]').trigger("click");
    expect(wrapper.emitted("archive")?.[0]).toEqual([{ account_id: 1, id: "PR_1" }]);

    await wrapper.get("article").trigger("mouseleave");
    expect(wrapper.find('button[aria-label="Archive"]').exists()).toBe(false);

    await wrapper.get("[data-row-title]").trigger("focusin");
    expect(wrapper.find('button[aria-label="Archive"]').exists()).toBe(true);
  });

  it("renders archived rows without asks, waits or Archive, with archived time", async () => {
    const archivedRow = sampleRow({
      state: "merged",
      status: "merged",
      archived_at: NOW - 2 * DAY,
      asks: [replyAsk("a1")],
      waiting: [makeTestWaiting({ kind: "review" })],
    });
    const wrapper = mountRow(archivedRow, { archived: true });
    expect(wrapper.find(".row__asks").exists()).toBe(false);
    expect(wrapper.get(".status").text()).toContain("Merged");
    expect(wrapper.get(".status__time").text()).toBe("archived 2d ago");
    await wrapper.get("article").trigger("mouseenter");
    expect(wrapper.find('button[aria-label="Archive"]').exists()).toBe(false);
    expect(wrapper.find('button[aria-label="Take out of the archive"]').exists()).toBe(true);
    await wrapper.get('button[aria-label="Take out of the archive"]').trigger("click");
    expect(wrapper.emitted("take-out")?.[0]).toEqual([{ account_id: 1, id: "PR_1" }]);
  });
});
