import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismAge from "@/components/ui/PRismAge.vue";
import { makeTestRow, makeTestWaiting } from "@/lib/testFixtures";
import { WAITING_TIP } from "@/lib/tips";
import { tooltipOf } from "@/testing/tooltips";
import WaitingLine from "./WaitingLine.vue";

const NOW = 1_000_000;

describe("WaitingLine", () => {
  it("renders nothing when there is nothing to say", () => {
    const wrapper = mount(WaitingLine, {
      props: { row: makeTestRow({ section: "needs_review", waiting: [] }), now: NOW },
    });
    expect(wrapper.find(".waiting").exists()).toBe(false);
    expect(wrapper.text()).toBe("");
  });

  it("renders the hourglass, text and its age", () => {
    const row = makeTestRow({
      status_since: NOW - 100,
      waiting: [makeTestWaiting({ kind: "checks", since: NOW - 3600, done: 8, total: 14 })],
    });
    const wrapper = mount(WaitingLine, { props: { row, now: NOW } });
    expect(wrapper.find(".waiting__hourglass").exists()).toBe(true);
    expect(wrapper.get(".waiting__text").text()).toBe("8 of 14 checks finished");
    const age = wrapper.findComponent(PRismAge);
    expect(age.exists()).toBe(true);
    expect(age.props("at")).toBe(NOW - 3600);
    expect(age.props("now")).toBe(NOW);
    expect(wrapper.find(".waiting__rest").exists()).toBe(false);
  });

  it("puts the items after the time behind a middle dot", () => {
    const row = makeTestRow({
      waiting: [
        makeTestWaiting({ kind: "review", since: NOW - 3600, reviewers: [{ kind: "person", name: "emeka", avatar_url: null }] }),
        makeTestWaiting({ kind: "checks", since: NOW - 1800, done: 12, total: 30 }),
      ],
    });
    const wrapper = mount(WaitingLine, { props: { row, now: NOW } });
    expect(wrapper.get(".waiting__text").text()).toBe("Waiting for emeka");
    expect(wrapper.get(".waiting__rest").text()).toBe("\u00b7 12 of 30 checks finished");
  });

  it("shows the empty waiting sentence without a time", () => {
    const row = makeTestRow({ section: "waiting", waiting: [] });
    const wrapper = mount(WaitingLine, { props: { row, now: NOW } });
    expect(wrapper.get(".waiting__text").text()).toBe(
      "GitHub is still working out whether it can be merged",
    );
    expect(wrapper.findComponent(PRismAge).exists()).toBe(false);
  });

  it.each([true, false])("explains the hourglass only when active (%s)", (active) => {
    const row = makeTestRow({ waiting: [makeTestWaiting({ kind: "auto_merge", since: NOW - 60 })] });
    const wrapper = mount(WaitingLine, { props: { row, now: NOW, active } });
    expect(tooltipOf(wrapper, ".waiting__hourglass")).toMatchObject({
      ...WAITING_TIP,
      side: "left",
      disabled: !active,
    });
  });

  it("wraps when asked and passes active to its age", () => {
    const row = makeTestRow({ waiting: [makeTestWaiting({ kind: "auto_merge", since: NOW - 60 })] });
    const wrapper = mount(WaitingLine, { props: { row, now: NOW, wrap: true, active: true } });
    expect(wrapper.get(".waiting").classes()).toContain("waiting--wrap");
    expect(wrapper.findComponent(PRismAge).props("active")).toBe(true);
  });
});
