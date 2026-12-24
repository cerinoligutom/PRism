import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatExactTime } from "@/lib/format";
import { makeTestAsk, makeTestPerson, makeTestRow, makeTestWaiting } from "@/lib/testFixtures";
import InboxAsk from "./InboxAsk.vue";
import InboxWaiting from "./InboxWaiting.vue";

const NOW = 1_000_000;

describe("InboxAsk", () => {
  it("renders the ask line, time and comment count", () => {
    const ask = makeTestAsk({
      key: "a1",
      kind: "mention",
      person: makeTestPerson("ben-okafor"),
      at: NOW - 4 * 3600,
      thread: "t1",
      comment: "c1",
      path: "src/worker.rs",
      line: 142,
      excerpt: "Can you check this?",
      count: 3,
      is_new: true,
    });
    const wrapper = mount(InboxAsk, {
      props: { ask, baseBranch: "main", now: NOW, active: false },
    });
    expect(wrapper.text()).toContain("ben-okafor mentioned you in worker.rs:142");
    expect(wrapper.text()).toContain("Can you check this?");
    expect(wrapper.text()).toContain("4h");
    expect(wrapper.text()).toContain("3 comments");
    expect(wrapper.get("button").classes()).toContain("ask--new");
    expect(wrapper.get("button").attributes("aria-label")).toContain("New: ");
    const tooltips = wrapper.findAllComponents(PRismTooltip);
    expect(tooltips.length).toBeGreaterThan(0);
    expect(tooltips.every((tooltip) => tooltip.props("disabled") === true)).toBe(true);
  });

  it("mounts the path and time tooltips only when the row is active", () => {
    const ask = makeTestAsk({
      kind: "reply",
      at: NOW - 4 * 3600,
      thread: "t1",
      path: "src/worker.rs",
      line: 12,
    });
    const inactive = mount(InboxAsk, {
      props: { ask, baseBranch: "main", now: NOW, active: false },
    });
    const inactiveTooltips = inactive.findAllComponents(PRismTooltip);
    expect(inactiveTooltips).toHaveLength(2);
    expect(inactiveTooltips.every((item) => item.props("disabled") === true)).toBe(true);
    const active = mount(InboxAsk, {
      props: { ask, baseBranch: "main", now: NOW, active: true },
    });
    const tooltips = active.findAllComponents(PRismTooltip);
    expect(tooltips).toHaveLength(2);
    expect(tooltips.every((item) => item.props("disabled") === false)).toBe(true);
    expect(tooltips.map((item) => item.props("text"))).toContain("src/worker.rs:12");
    expect(tooltips.map((item) => item.props("text"))).toContain(
      formatExactTime(ask.at),
    );
  });

  it("uses danger and success tones", () => {
    const danger = mount(InboxAsk, {
      props: {
        ask: makeTestAsk({ kind: "checks_failed", count: 2, names: ["lint", "test"] }),
        baseBranch: "main",
        now: NOW,
        active: false,
      },
    });
    expect(danger.get("button").classes()).toContain("ask--danger");
    const success = mount(InboxAsk, {
      props: {
        ask: makeTestAsk({ kind: "ready", names: ["ada"], person: makeTestPerson("ada") }),
        baseBranch: "main",
        now: NOW,
        active: false,
      },
    });
    expect(success.get("button").classes()).toContain("ask--ok");
  });

  it("opens the ask or its URL on click", async () => {
    const ask = makeTestAsk({ key: "a1", kind: "reply" });
    const wrapper = mount(InboxAsk, {
      props: { ask, baseBranch: "main", now: NOW, active: false },
    });
    await wrapper.get("button").trigger("click");
    expect(wrapper.emitted("open")?.[0]).toEqual(["a1"]);
    expect(wrapper.emitted("open-url")).toBeUndefined();

    await wrapper.get("button").trigger("click", { ctrlKey: true });
    expect(wrapper.emitted("open-url")?.[0]).toEqual([ask.url]);

    await wrapper.get("button").trigger("auxclick", { button: 1 });
    expect(wrapper.emitted("open-url")).toHaveLength(2);
  });
});

describe("InboxWaiting", () => {
  it("joins multiple waiting lines and uses the row author", () => {
    const row = makeTestRow({
      author: makeTestPerson("ada"),
      waiting: [
        makeTestWaiting({
          kind: "review",
          since: NOW - 86_400,
          reviewers: [
            { kind: "person", name: "emeka", avatar_url: null },
            { kind: "team", name: "acme/platform", avatar_url: null },
          ],
        }),
        makeTestWaiting({ kind: "checks", done: 12, total: 30 }),
        makeTestWaiting({ kind: "author" }),
      ],
    });
    const wrapper = mount(InboxWaiting, { props: { row, now: NOW } });
    expect(wrapper.text()).toContain("Waiting for emeka and acme/platform, asked 1d ago");
    expect(wrapper.text()).toContain("12 of 30 checks finished");
    expect(wrapper.text()).toContain("Waiting for ada to act on your review");
  });

  it("renders nothing for a row that doesn't wait", () => {
    const wrapper = mount(InboxWaiting, {
      props: { row: makeTestRow({ waiting: [], section: "drafts" }), now: NOW },
    });
    expect(wrapper.text()).toBe("");
  });
});
