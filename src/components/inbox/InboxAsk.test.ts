import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import AskMark from "@/components/ui/AskMark.vue";
import PRismAge from "@/components/ui/PRismAge.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { makeTestAsk, makeTestPerson } from "@/lib/testFixtures";
import { askTip } from "@/lib/tips";
import { tooltipOf } from "@/testing/tooltips";
import InboxAsk from "./InboxAsk.vue";

const NOW = 1_000_000;
const DAY = 86_400;

describe("InboxAsk", () => {
  it("renders the ask line, mark, time and comment count", () => {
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
    const mark = wrapper.findComponent(AskMark);
    expect(mark.props("look")).toBe("new");
    expect(mark.attributes("aria-hidden")).toBe("true");
    const tooltips = wrapper.findAllComponents(PRismTooltip);
    expect(tooltips.length).toBeGreaterThan(0);
    expect(tooltips.every((tooltip) => tooltip.props("disabled") === true)).toBe(true);
  });

  it("shows a new ask solid and a seen one outlined", () => {
    const fresh = mount(InboxAsk, {
      props: { ask: makeTestAsk({ kind: "reply", is_new: true }), baseBranch: "main", now: NOW, active: false },
    });
    const seen = mount(InboxAsk, {
      props: { ask: makeTestAsk({ kind: "reply", is_new: false }), baseBranch: "main", now: NOW, active: false },
    });
    expect(fresh.findComponent(AskMark).props("look")).toBe("new");
    expect(seen.findComponent(AskMark).props("look")).toBe("seen");
    expect(seen.get(".ask-mark").classes()).not.toContain("ask-mark--new");
  });

  it.each([
    [true, "new"],
    [false, "seen"],
  ] as const)("explains its icon (new: %s)", (isNew, look) => {
    const wrapper = mount(InboxAsk, {
      props: {
        ask: makeTestAsk({ kind: "mention", is_new: isNew }),
        baseBranch: "main",
        now: NOW,
        active: true,
      },
    });
    expect(tooltipOf(wrapper, ".ask-mark")).toMatchObject({
      ...askTip("mention", look),
      side: "left",
      disabled: false,
    });
  });

  it("mounts the tooltips of the icon, the path and the time only when the row is active", () => {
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
    expect(inactiveTooltips).toHaveLength(3);
    expect(inactiveTooltips.every((item) => item.props("disabled") === true)).toBe(true);
    expect(inactive.findComponent(PRismAge).props("active")).toBe(false);

    const active = mount(InboxAsk, {
      props: { ask, baseBranch: "main", now: NOW, active: true },
    });
    const tooltips = active.findAllComponents(PRismTooltip);
    expect(tooltips).toHaveLength(3);
    expect(tooltips.every((item) => item.props("disabled") === false)).toBe(true);
    expect(tooltips.map((item) => item.props("text"))).toContain("src/worker.rs:12");
    expect(active.findComponent(PRismAge).props("active")).toBe(true);
    expect(active.findComponent(PRismAge).props("at")).toBe(ask.at);
  });

  it("marks an old ask in its label and time", () => {
    const ask = makeTestAsk({ kind: "reply", at: NOW - 8 * DAY });
    const wrapper = mount(InboxAsk, {
      props: { ask, baseBranch: "main", now: NOW, active: false },
    });
    expect(wrapper.get("button").attributes("aria-label")).toContain(", more than a week");
    expect(wrapper.get(".age").classes()).toContain("age--old");
    expect(wrapper.find(".age__clock").exists()).toBe(true);
    expect(wrapper.text()).toContain("1w");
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
