import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismFace from "@/components/ui/PRismFace.vue";
import { HOUR } from "@/lib/format";
import { makeTestReviewerState } from "@/lib/testFixtures";
import ReviewersTip from "./ReviewersTip.vue";

const NOW = 1_000_000;

describe("ReviewersTip", () => {
  it("shows each reviewer with a face, sentence and time", () => {
    const reviewers = [
      makeTestReviewerState("ada", "approved", { at: NOW - 4 * HOUR }),
      makeTestReviewerState("ben-okafor", "changes_requested", { at: NOW - 2 * HOUR }),
      makeTestReviewerState("dana-k", "dismissed", { at: NOW - HOUR }),
    ];
    const wrapper = mount(ReviewersTip, { props: { reviewers, now: NOW } });
    expect(wrapper.findAllComponents(PRismFace)).toHaveLength(3);
    expect(wrapper.findAll(".tip-grid__text").map((item) => item.text())).toEqual([
      "ada approved 4h\u00a0ago",
      "ben-okafor requested changes 2h\u00a0ago",
      "dana-k's review was dismissed 1h\u00a0ago",
    ]);
    expect(wrapper.text()).toContain("\u00a0ago");
  });

  it("puts you first and capitalises you, your and a hidden reviewer", () => {
    const reviewers = [
      makeTestReviewerState("ada", "approved", { at: null }),
      makeTestReviewerState("me", "pending", { isYou: true, at: null }),
      makeTestReviewerState("", "commented", { at: null }),
    ];
    const wrapper = mount(ReviewersTip, { props: { reviewers, now: NOW } });
    expect(wrapper.findAll(".tip-grid__text").map((item) => item.text())).toEqual([
      "You were asked",
      "ada approved",
      "A hidden reviewer commented",
    ]);
  });

  it("leaves out the time when it is unknown", () => {
    const wrapper = mount(ReviewersTip, {
      props: { reviewers: [makeTestReviewerState("ada", "commented", { at: null })], now: NOW },
    });
    expect(wrapper.get(".tip-grid__text").text()).toBe("ada commented");
  });
});
