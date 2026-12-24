import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { ReviewerState } from "@/api/types";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import ChecksStat from "./ChecksStat.vue";
import ReviewersStat from "./ReviewersStat.vue";
import ThreadStat from "./ThreadStat.vue";

function reviewer(
  name: string,
  progress: ReviewerState["progress"],
  kind: ReviewerState["reviewer"]["kind"] = "person",
): ReviewerState {
  return {
    reviewer: { kind, name, avatar_url: null },
    is_you: false,
    progress,
    at: 1_000,
  };
}

describe("ThreadStat", () => {
  it("shows a dash when there are no threads", () => {
    const wrapper = mount(ThreadStat, {
      props: { threads: { needs_you: 0, open: 0, resolved: 0 } },
    });
    expect(wrapper.text()).toBe("-");
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("No threads");
  });

  it("shows open threads first, bolds the ones needing you and draws the bar", () => {
    const wrapper = mount(ThreadStat, {
      props: { threads: { needs_you: 2, open: 3, resolved: 7 } },
    });
    expect(wrapper.text()).toContain("5 open");
    expect(wrapper.get("b").text()).toBe("5");
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe(
      "5 open, 7 resolved threads",
    );
    expect(wrapper.find(".threads__you").exists()).toBe(true);
    expect(wrapper.find(".threads__open").exists()).toBe(true);
    expect(wrapper.find(".threads__resolved").exists()).toBe(true);
  });

  it("shows resolved when nothing is open and the mini count in compact rows", () => {
    const resolved = mount(ThreadStat, {
      props: { threads: { needs_you: 0, open: 0, resolved: 4 } },
    });
    expect(resolved.text()).toBe("4 resolved");
    const mini = mount(ThreadStat, {
      props: { threads: { needs_you: 1, open: 2, resolved: 1 }, mini: true },
    });
    expect(mini.text()).toBe("3");
    expect(mini.get('[role="img"]').attributes("aria-label")).toBe("3 open, 1 resolved threads");
    const none = mount(ThreadStat, {
      props: { threads: { needs_you: 0, open: 0, resolved: 2 }, mini: true },
    });
    expect(none.find(".threads-mini").exists()).toBe(false);
  });
  it("only mounts its thread tooltip while the row is active", () => {
    const counts = { needs_you: 2, open: 3, resolved: 5 };
    const inactive = mount(ThreadStat, { props: { threads: counts } });
    expect(inactive.getComponent(PRismTooltip).props("disabled")).toBe(true);
    const active = mount(ThreadStat, { props: { threads: counts, active: true } });
    expect(active.getComponent(PRismTooltip).props("disabled")).toBe(false);
    expect(active.getComponent(PRismTooltip).props("text")).toBe(
      "2 need you, 3 open, 5 resolved",
    );
  });
});

describe("ReviewersStat", () => {
  it("shows a dash when nobody is a reviewer", () => {
    const wrapper = mount(ReviewersStat, { props: { reviewers: [] } });
    expect(wrapper.text()).toBe("-");
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("No reviewers");
  });

  it("shows up to three reviewers with their states and a +N for the rest", () => {
    const wrapper = mount(ReviewersStat, {
      props: {
        reviewers: [
          reviewer("ben-okafor", "changes_requested"),
          reviewer("chi", "commented"),
          reviewer("farah-h", "pending"),
          reviewer("acme/platform", "approved", "team"),
        ],
      },
    });
    expect(wrapper.findAll(".reviewer")).toHaveLength(3);
    expect(wrapper.text()).toContain("+1");
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe(
      "Reviewers: ben-okafor changes requested, chi commented, farah-h asked, acme/platform approved",
    );
    expect(wrapper.find(".reviewer__state--changes").exists()).toBe(true);
    expect(wrapper.find(".reviewer__state--commented").exists()).toBe(true);
    expect(wrapper.find(".reviewer__state--pending").exists()).toBe(true);
  });

  it("uses the team icon for team reviewers", () => {
    const wrapper = mount(ReviewersStat, {
      props: {
        reviewers: [reviewer("acme/platform", "approved", "team")],
      },
    });
    expect(wrapper.find(".reviewer__team").exists()).toBe(true);
    expect(wrapper.find(".reviewer__state--approved").exists()).toBe(true);
  });
  it("can hide the empty reviewer placeholder in the narrow row", () => {
    const wrapper = mount(ReviewersStat, { props: { reviewers: [], hideEmpty: true } });
    expect(wrapper.find(".none").exists()).toBe(false);
    expect(wrapper.text()).toBe("");
  });

  it("only mounts its reviewer tooltip while the row is active", () => {
    const reviewers = [
      reviewer("ada", "approved"),
      reviewer("ben", "pending"),
    ];
    const inactive = mount(ReviewersStat, { props: { reviewers } });
    expect(inactive.getComponent(PRismTooltip).props("disabled")).toBe(true);
    const active = mount(ReviewersStat, { props: { reviewers, active: true } });
    expect(active.getComponent(PRismTooltip).props("disabled")).toBe(false);
    expect(active.getComponent(PRismTooltip).props("text")).toBe(
      "ada approved\nben was asked",
    );
  });
});

describe("ChecksStat", () => {
  it("shows a dash when there are no checks", () => {
    const wrapper = mount(ChecksStat, {
      props: { checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 } },
    });
    expect(wrapper.text()).toBe("-");
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe("No checks");
  });

  it("can hide the empty checks placeholder in the narrow row", () => {
    const wrapper = mount(ChecksStat, {
      props: {
        checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
        hideEmpty: true,
      },
    });
    expect(wrapper.find(".none").exists()).toBe(false);
    expect(wrapper.text()).toBe("");
  });

  it("only mounts its checks tooltip while the row is active", () => {
    const checks = { state: "failed" as const, total: 31, passed: 29, failed: 2, running: 0 };
    const inactive = mount(ChecksStat, { props: { checks } });
    expect(inactive.getComponent(PRismTooltip).props("disabled")).toBe(true);
    const active = mount(ChecksStat, { props: { checks, active: true } });
    expect(active.getComponent(PRismTooltip).props("disabled")).toBe(false);
    expect(active.getComponent(PRismTooltip).props("text")).toBe("2 of 31 failed");
  });

  it.each([
    ["passed", 12, 12, 0, 0, "12", "Checks passed: 12 of 12"],
    ["failed", 31, 29, 2, 0, "2/31", "2 of 31 checks failed"],
    ["running", 14, 8, 0, 6, "8/14", "Checks running: 8 of 14 finished"],
  ] as const)(
    "describes %s checks",
    (state, total, passed, failed, running, text, label) => {
      const wrapper = mount(ChecksStat, {
        props: { checks: { state, total, passed, failed, running } },
      });
      expect(wrapper.text()).toBe(text);
      expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe(label);
      expect(wrapper.get(".checks").classes()).toContain(`checks--${state}`);
    },
  );
});
