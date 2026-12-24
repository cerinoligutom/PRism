import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismCheckSign from "@/components/ui/PRismCheckSign.vue";
import PRismCount from "@/components/ui/PRismCount.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import ChecksSignal from "./ChecksSignal.vue";

const CHECKS = {
  none: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
  running: { state: "running", total: 14, passed: 8, failed: 0, running: 6 },
  runningMixed: { state: "running", total: 14, passed: 8, failed: 2, running: 4 },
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

  it("shows an empty ring when checks are expected and starting, without a number", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.none, starting: true } });
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("The checks haven't started yet");
    expect(wrapper.text()).toBe("");
    expect(wrapper.findComponent(PRismCount).exists()).toBe(false);
    const sign = wrapper.findComponent(PRismCheckSign);
    expect(sign.props("state")).toBe("none");
    expect(sign.props("done")).toBe(0);
    expect(sign.props("total")).toBe(0);
    expect(wrapper.findComponent(PRismTooltip).props("disabled")).toBe(true);
  });

  it("draws a running ring with the finished count and the passed count", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.running } });
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("8 of 14 checks finished");
    expect(wrapper.findComponent(PRismCount).text()).toBe("8/14");
    const sign = wrapper.findComponent(PRismCheckSign);
    expect(sign.props("state")).toBe("running");
    expect(sign.props("done")).toBe(8);
    expect(sign.props("total")).toBe(14);
    expect(wrapper.get('[role="img"]').classes()).toContain("checks--running");
  });

  it("puts the finished ones in the ring and the passed ones in the number", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.runningMixed } });
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("10 of 14 checks finished");
    expect(wrapper.findComponent(PRismCount).text()).toBe("8/14");
    const sign = wrapper.findComponent(PRismCheckSign);
    expect(sign.props("done")).toBe(10);
    expect(sign.props("total")).toBe(14);
  });

  it("fits a long count out of all", () => {
    const wrapper = mount(ChecksSignal, {
      props: { checks: { state: "running", total: 130, passed: 112, failed: 0, running: 18 } },
    });
    expect(wrapper.findComponent(PRismCount).text()).toBe("112/130");
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("112 of 130 checks finished");
    expect(wrapper.findComponent(PRismCheckSign).props("done")).toBe(112);
  });

  it("draws an x with the passed count when failed", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.failed } });
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("2 of 31 checks failed");
    expect(wrapper.findComponent(PRismCount).text()).toBe("29/31");
    const sign = wrapper.findComponent(PRismCheckSign);
    expect(sign.props("state")).toBe("failed");
    expect(wrapper.get('[role="img"]').classes()).toContain("checks--failed");
  });

  it("uses the one check labels and counts", () => {
    const failed = mount(ChecksSignal, { props: { checks: CHECKS.failedOne } });
    expect(failed.get('[role="img"]').attributes("aria-label")).toBe("The check failed");
    expect(failed.findComponent(PRismCount).text()).toBe("0/1");
    expect(failed.findComponent(PRismCheckSign).props("state")).toBe("failed");
    const passed = mount(ChecksSignal, { props: { checks: CHECKS.passedOne } });
    expect(passed.get('[role="img"]').attributes("aria-label")).toBe("The check passed");
    expect(passed.findComponent(PRismCount).text()).toBe("1/1");
    expect(passed.findComponent(PRismCheckSign).props("state")).toBe("passed");
  });

  it("draws a tick with the passed count when passed", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.passed } });
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("All 12 checks passed");
    expect(wrapper.findComponent(PRismCount).text()).toBe("12/12");
    expect(wrapper.findComponent(PRismCheckSign).props("state")).toBe("passed");
    expect(wrapper.find(".mark").exists()).toBe(false);
  });

  it("enables its tooltip only when active", () => {
    const wrapper = mount(ChecksSignal, { props: { checks: CHECKS.passed, active: true } });
    expect(wrapper.findComponent(PRismTooltip).props("disabled")).toBe(false);
  });
});
