import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismCount from "@/components/ui/PRismCount.vue";
import PRismFace from "@/components/ui/PRismFace.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { makeTestReviewerState } from "@/lib/testFixtures";
import ReviewersSignal from "./ReviewersSignal.vue";

const NOW = 1_000_000;
const people = ["ada", "ben", "chi", "dana", "emeka"].map((name) =>
  makeTestReviewerState(name, "pending"),
);

describe("ReviewersSignal", () => {
  it("labels an empty slot without text or a tooltip", () => {
    const wrapper = mount(ReviewersSignal, { props: { reviewers: [], now: NOW } });
    expect(wrapper.attributes("role")).toBe("img");
    expect(wrapper.attributes("aria-label")).toBe("No reviewers");
    expect(wrapper.text()).toBe("");
    expect(wrapper.findComponent(PRismTooltip).exists()).toBe(false);
    expect(wrapper.findComponent(PRismFace).exists()).toBe(false);
  });

  it("puts you first and uses the full label", () => {
    const you = makeTestReviewerState("me", "pending", { isYou: true });
    const ada = makeTestReviewerState("ada", "approved");
    const wrapper = mount(ReviewersSignal, { props: { reviewers: [ada, you], now: NOW } });
    expect(wrapper.get('[role="img"]').attributes("aria-label")).toBe(
      "Reviewers: you were asked, ada approved",
    );
    expect(wrapper.findComponent(PRismFace).props("state")).toEqual(you);
    expect(wrapper.findComponent(PRismTooltip).props("disabled")).toBe(true);
    expect(
      mount(ReviewersSignal, { props: { reviewers: [ada], now: NOW, active: true } })
        .findComponent(PRismTooltip)
        .props("disabled"),
    ).toBe(false);
  });

  it("counts the approvals behind the faces, unless it's told not to", () => {
    const reviewers = [
      makeTestReviewerState("ada", "approved"),
      makeTestReviewerState("ben", "pending"),
    ];
    const wrapper = mount(ReviewersSignal, { props: { reviewers, now: NOW } });
    expect(wrapper.getComponent(PRismCount).text()).toBe("1/2");
    const bare = mount(ReviewersSignal, { props: { reviewers, now: NOW, counted: false } });
    expect(bare.findComponent(PRismCount).exists()).toBe(false);
  });

  it.each([
    [3, 3, null, "+2"],
    [4, 3, "+2", "+3"],
    [5, 3, "+3", "+4"],
    [3, 4, null, "+2"],
    [4, 4, null, "+3"],
    [5, 4, "+2", "+4"],
  ] as const)(
    "counts %i people with %i places",
    (count, places, more, slimMore) => {
      const wrapper = mount(ReviewersSignal, {
        props: { reviewers: people.slice(0, count), now: NOW, places },
      });
      const faces = wrapper.get('[role="img"]');
      expect(wrapper.findAllComponents(PRismFace)).toHaveLength(
        more === null ? count : places - 1,
      );
      if (more === null) {
        expect(wrapper.find(".faces__more:not(.faces__more--slim)").exists()).toBe(false);
      } else {
        expect(wrapper.get(".faces__more:not(.faces__more--slim)").text()).toBe(more);
      }
      expect(wrapper.get(".faces__more--slim").text()).toBe(slimMore);
      expect(faces.classes()).toContain("faces--many");
    },
  );
});
