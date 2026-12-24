import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismMeter from "@/components/ui/PRismMeter.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import ThreadsSignal from "./ThreadsSignal.vue";

const threads = (needs_you: number, open: number, resolved: number) => ({ needs_you, open, resolved });

describe("ThreadsSignal", () => {
  it("labels an empty slot without text or a tooltip", () => {
    const wrapper = mount(ThreadsSignal, { props: { threads: threads(0, 0, 0) } });
    expect(wrapper.attributes("role")).toBe("img");
    expect(wrapper.attributes("aria-label")).toBe("No threads");
    expect(wrapper.text()).toBe("");
    expect(wrapper.findComponent(PRismTooltip).exists()).toBe(false);
    expect(wrapper.findComponent(PRismMeter).exists()).toBe(false);
  });

  it("draws the count, bar and a tooltip disabled unless active", () => {
    const wrapper = mount(ThreadsSignal, { props: { threads: threads(3, 2, 7) } });
    const signal = wrapper.get('[role="img"]');
    expect(signal.attributes("aria-label")).toBe("Threads: 3 need you, 2 open, 7 resolved");
    expect(wrapper.get(".threads__count").text()).toBe("3");
    expect(signal.classes()).toContain("threads--you");
    const meter = wrapper.findComponent(PRismMeter);
    expect(meter.props("length")).toBe(1);
    expect(meter.props("parts")).toEqual([
      { kind: "you", count: 3 },
      { kind: "open", count: 2 },
      { kind: "resolved", count: 7 },
    ]);
    expect(wrapper.findComponent(PRismTooltip).props("disabled")).toBe(true);

    const active = mount(ThreadsSignal, { props: { threads: threads(3, 2, 7), active: true } });
    expect(active.findComponent(PRismTooltip).props("disabled")).toBe(false);
  });

  it("counts needs you, then open, then nothing", () => {
    expect(
      mount(ThreadsSignal, { props: { threads: threads(0, 2, 1) } }).get(".threads__count").text(),
    ).toBe("2");
    const openOnly = mount(ThreadsSignal, { props: { threads: threads(0, 2, 1) } });
    expect(openOnly.get('[role="img"]').classes()).not.toContain("threads--you");
    const resolvedOnly = mount(ThreadsSignal, { props: { threads: threads(0, 0, 9) } });
    expect(resolvedOnly.text()).toBe("");
    expect(resolvedOnly.get(".threads__count").text()).toBe("");
  });

  it("passes the bar length from the thread total", () => {
    const one = mount(ThreadsSignal, { props: { threads: threads(1, 0, 0) } });
    expect(one.findComponent(PRismMeter).props("length")).toBe(0.125);
    const forty = mount(ThreadsSignal, { props: { threads: threads(0, 0, 40) } });
    expect(forty.findComponent(PRismMeter).props("length")).toBe(1);
  });
});
