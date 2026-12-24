import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismMark from "@/components/ui/PRismMark.vue";
import PRismRing from "@/components/ui/PRismRing.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import ChecksSignal from "./ChecksSignal.vue";

const CHECKS = {
  none: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
  running: { state: "running", total: 14, passed: 8, failed: 0, running: 6 },
  failed: { state: "failed", total: 31, passed: 29, failed: 2, running: 0 },
  failedOne: { state: "failed", total: 1, passed: 0, failed: 1, running: 0 },
  passed: { state: "passed", total: 12, passed: 12, failed: 0, running: 0 },
  passedOne: { state: "passed", total: 1, passed: 1, failed: 0, running: 0 },
} as const;

describe("ChecksSignal", () => {
  it("labels an empty slot without text or a tooltip", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.none } });
    expect(wrapper.attributes("role")).toBe("img");
    expect(wrapper.attributes("aria-label")).toBe("No checks");
    expect(wrapper.text()).toBe("");
    expect(wrapper.findComponent(PRismTooltip).exists()).toBe(false);
  });

  it("shows an empty ring when checks are expected and starting", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.none, starting: true } });
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("The checks haven't started yet");
    expect(wrapper.text()).toBe("");
    const ring = wrapper.findComponent(PRismRing);
    expect(ring.props("done")).toBe(0);
    expect(ring.props("total")).toBe(0);
    expect(wrapper.findComponent(PRismTooltip).props("disabled")).toBe(true);
  });

  it("draws a running ring with the finished count", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.running } });
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("8 of 14 checks finished");
    expect(wrapper.get(".checks__number").text()).toBe("8/14");
    expect(wrapper.findComponent(PRismRing).props("done")).toBe(8);
    expect(wrapper.findComponent(PRismRing).props("total")).toBe(14);
    expect(wrapper.get('[role="img"]').classes()).toContain("checks--running");
  });

  it("shows only the finished ones from 100 checks on", () => {
    const wrapper = mount(ChecksSignal, {
      props: { checks: { state: "running", total: 130, passed: 112, failed: 0, running: 18 } },
    });
    expect(wrapper.get(".checks__number").text()).toBe("112");
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("112 of 130 checks finished");
  });

  it("draws a red disc with the failed count", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.failed } });
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("2 of 31 checks failed");
    expect(wrapper.get(".checks__number").text()).toBe("2");
    const mark = wrapper.findComponent(PRismMark);
    expect(mark.props("kind")).toBe("stop");
    expect(wrapper.get('[role="img"]').classes()).toContain("checks--failed");
  });

  it("uses the one check labels", () => {
    const failed = mount(ChecksSignal, { props: { checks: CHECKS.failedOne } });
    expect(failed.get('[role="img"]').attributes("aria-label")).toBe("The check failed");
    expect(failed.get(".checks__number").text()).toBe("1");
    const passed = mount(ChecksSignal, { props: { checks: CHECKS.passedOne } });
    expect(passed.get('[role="img"]').attributes("aria-label")).toBe("The check passed");
    expect(passed.get(".checks__number").text()).toBe("1");
  });

  it("draws a tick with the total count when passed", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.passed } });
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("All 12 checks passed");
    expect(wrapper.get(".checks__number").text()).toBe("12");
    expect(wrapper.find(".checks__tick").exists()).toBe(true);
    expect(wrapper.findComponent(PRismMark).exists()).toBe(false);
  });

  it("enables its tooltip only when active", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.passed, active: true } });
    expect(wrapper.findComponent(PRismTooltip).props("disabled")).toBe(false);
  });
});
