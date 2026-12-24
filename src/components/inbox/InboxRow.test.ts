import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";
import { nextTick } from "vue";

import type { Row } from "@/api/types";
import PRismAge from "@/components/ui/PRismAge.vue";
import PRismLabel from "@/components/ui/PRismLabel.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatExactTime } from "@/lib/format";
import { unravelUrl } from "@/lib/links";
import { DELETED_ACCOUNT } from "@/lib/names";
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
  options: { compact?: boolean; open?: boolean; archived?: boolean; attached?: boolean } = {},
) {
  return mount(InboxRow, {
    attachTo: options.attached ? document.body : undefined,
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
  it("shows the title, labels, meta, mark and four signal slots", () => {
    const wrapper = mountRow();
    const title = wrapper.get("[data-row-title]");
    expect(title.text()).toBe("Cache GraphQL answers by cursor pair");
    expect(title.attributes("href")).toBe("https://github.com/acme/web/pull/482");
    expect(title.attributes("aria-label")).toBe(
      "Cache GraphQL answers by cursor pair, new",
    );
    expect(wrapper.get(".row__labels").text()).toContain("performance");
    expect(wrapper.findComponent(PRismLabel).props("quiet")).toBe(true);
    const meta = wrapper.get(".row__meta").text();
    expect(meta).toContain("acme/web");
    expect(meta).toContain("#482");
    expect(meta).toContain("you");
    expect(meta).toContain("+847 -203");
    expect(wrapper.find(".mono").exists()).toBe(false);
    expect(wrapper.findAll(".row__signals > *")).toHaveLength(4);
    expect(wrapper.get(".row__signals").text()).toContain("Changes requested");
    const labels = wrapper
      .findAll('.row__signals [role="img"]')
      .map((item) => item.attributes("aria-label"));
    expect(labels).toContain("Threads: 2 need you, 3 open, 7 resolved");
    expect(labels).toContain("Reviewers: ben-okafor requested changes, ada approved");
    expect(labels).toContain("All 12 checks passed");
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

  it("names a missing author as the deleted account", () => {
    const wrapper = mountRow(sampleRow({ author: null }));
    expect(wrapper.get(".row__meta__author").text()).toContain(DELETED_ACCOUNT);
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

  it("keeps the four slots in order, empty and labelled when there is nothing to show", () => {
    const wrapper = mountRow(
      sampleRow({
        threads: { needs_you: 0, open: 0, resolved: 0 },
        reviewers: [],
        checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
      }),
    );
    const slots = Array.from(wrapper.get(".row__signals").element.children);
    expect(slots).toHaveLength(4);
    expect(slots[0]?.querySelector(".threads--empty")).not.toBeNull();
    expect(slots[1]?.querySelector(".faces--empty")).not.toBeNull();
    expect(slots[2]?.querySelector(".checks--empty")).not.toBeNull();
    expect(slots[3]?.classList.contains("status")).toBe(true);
    expect(slots[0]?.textContent).toBe("");
    expect(slots[1]?.textContent).toBe("");
    expect(slots[2]?.textContent).toBe("");
    const labels = wrapper
      .findAll(".row__signals [role=\"img\"]")
      .map((item) => item.attributes("aria-label"));
    expect(labels).toEqual(["No threads", "No reviewers", "No checks"]);
  });

  it.each([
    ["draft", "draft", "Draft"],
    ["in_review", "review", "In review"],
    ["changes_requested", "stop", "Changes requested"],
    ["approved", "go", "Approved"],
    ["merged", "merged", "Merged"],
  ] as const)("agrees the mark and the word for %s", (status, kind, word) => {
    const wrapper = mountRow(sampleRow({ status, checks: { state: "passed", total: 12, passed: 12, failed: 0, running: 0 } }));
    expect(wrapper.get(".row__mark").classes()).toContain(`mark--${kind}`);
    expect(wrapper.get(".status b").text()).toBe(word);
  });

  it("agrees on almost, conflicts and ready to merge", () => {
    const almost = mountRow(
      sampleRow({ status: "approved", checks: { state: "running", total: 14, passed: 8, failed: 0, running: 6 } }),
    );
    expect(almost.get(".row__mark").classes()).toContain("mark--almost");
    expect(almost.get(".status b").text()).toBe("Approved");

    const conflicts = mountRow(
      sampleRow({
        status: "approved",
        has_conflicts: true,
        asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY, person: null })],
      }),
    );
    expect(conflicts.get(".row__mark").classes()).toContain("mark--conflicts");
    expect(conflicts.get(".status b").text()).toBe("Conflicts");

    const ready = mountRow(
      sampleRow({
        status: "in_review",
        asks: [makeTestAsk({ kind: "ready", at: NOW - 1200, person: null })],
      }),
    );
    expect(ready.get(".row__mark").classes()).toContain("mark--go");
    expect(ready.get(".status b").text()).toBe("Ready to merge");
  });

  it("shows the status word to sighted users only and keeps the mark for screen readers", () => {
    const wrapper = mountRow();
    expect(wrapper.get(".status").attributes("aria-hidden")).toBe("true");
    const mark = wrapper.get(".row__mark");
    expect(mark.attributes("role")).toBe("img");
    expect(mark.attributes("aria-hidden")).toBeUndefined();
    expect(mark.attributes("aria-label")).toBe("Changes requested for 4h");
    expect(wrapper.get(".row__mark").classes()).toContain("mark--stop");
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

  it("shows a four-digit pull request number the way GitHub writes it", () => {
    const wrapper = mountRow(sampleRow({ number: 1188 }));
    expect(wrapper.get(".row__meta__repo").text()).toContain("#1188");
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

  it("counts the faces that don't fit with +N", () => {
    const reviewers = Array.from({ length: 5 }, (_, index) => ({
      reviewer: { kind: "person" as const, name: `person-${index}`, avatar_url: null },
      is_you: false,
      progress: "pending" as const,
      at: NOW - 3600,
    }));
    const five = mountRow(sampleRow({ reviewers }));
    expect(five.findAll(".face")).toHaveLength(2);
    expect(five.get(".faces__more:not(.faces__more--slim)").text()).toBe("+3");
    expect(five.get(".faces__more--slim").text()).toBe("+4");
    const four = mountRow(sampleRow({ reviewers: reviewers.slice(0, 4) }));
    expect(four.findAll(".face")).toHaveLength(2);
    expect(four.get(".faces__more:not(.faces__more--slim)").text()).toBe("+2");
    const three = mountRow(sampleRow({ reviewers: reviewers.slice(0, 3) }));
    expect(three.findAll(".face")).toHaveLength(3);
    expect(three.find(".faces__more:not(.faces__more--slim)").exists()).toBe(false);
    expect(three.get(".faces__more--slim").text()).toBe("+2");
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
    expect(wrapper.text()).toContain("Waiting for emeka");
    expect(wrapper.findComponent(PRismAge).props("at")).toBe(NOW - DAY);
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
    const wrapper = mountRow(sampleRow(), { attached: true });
    expect(wrapper.find('button[aria-label="Open on GitHub"]').exists()).toBe(false);
    const inactiveTooltips = wrapper.findAllComponents(PRismTooltip);
    expect(inactiveTooltips.length).toBeGreaterThan(0);
    expect(inactiveTooltips.every((item) => item.props("disabled") === true)).toBe(true);

    await wrapper.get("article").trigger("mouseenter");
    const buttons = wrapper.findAll(".row__action");
    expect(buttons.map((button) => button.attributes("aria-label"))).toEqual([
      "Archive",
      "Open on Unravel",
      "Open on GitHub",
    ]);
    expect(wrapper.get("article").classes()).toContain("row--active");
    const activeTooltips = wrapper
      .findAllComponents(PRismTooltip)
      .filter((item) => item.props("disabled") === false);
    expect(activeTooltips.length).toBeGreaterThan(0);
    expect(activeTooltips.map((item) => item.props("text"))).toContain(
      formatExactTime(NOW - 3 * DAY),
    );
    expect(wrapper.findComponent(PRismAge).props("active")).toBe(true);
    expect(wrapper.get(".row__mark").attributes("aria-label")).toBe("Changes requested for 4h");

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

    wrapper.get<HTMLElement>("[data-row-title]").element.focus();
    await nextTick();
    expect(wrapper.find('button[aria-label="Archive"]').exists()).toBe(true);
    wrapper.unmount();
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
    expect(wrapper.get(".status").classes()).toContain("status--archived");
    expect(wrapper.get(".status__time").text()).toBe("archived 2d ago");
    expect(wrapper.get(".row__opened-narrow").text()).toContain("archived 2d ago");
    expect(wrapper.get(".status").attributes("aria-hidden")).toBeUndefined();
    expect(wrapper.get(".row__mark").attributes("role")).toBe("img");
    await wrapper.get("article").trigger("mouseenter");
    const archiveTooltips = wrapper
      .findAllComponents(PRismTooltip)
      .filter((item) => item.props("disabled") === false)
      .map((item) => item.props("text"));
    expect(archiveTooltips).toContain(formatExactTime(NOW - 2 * DAY));
    expect(wrapper.find('button[aria-label="Archive"]').exists()).toBe(false);
    expect(wrapper.find('button[aria-label="Take out of the archive"]').exists()).toBe(true);
    await wrapper.get('button[aria-label="Take out of the archive"]').trigger("click");
    expect(wrapper.emitted("take-out")?.[0]).toEqual([{ account_id: 1, id: "PR_1" }]);
  });
});
