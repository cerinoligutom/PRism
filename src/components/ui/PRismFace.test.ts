import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import { makeTestReviewerState } from "@/lib/testFixtures";
import PRismFace from "./PRismFace.vue";

describe("PRismFace", () => {
  it("renders a person through PRismAvatar without its own tooltip or border", () => {
    const wrapper = mount(PRismFace, {
      props: { state: makeTestReviewerState("ada", "pending") },
    });
    expect(wrapper.attributes("aria-hidden")).toBe("true");
    const avatar = wrapper.findComponent(PRismAvatar);
    expect(avatar.exists()).toBe(true);
    expect(avatar.props("tooltip")).toBeNull();
    expect(wrapper.classes()).toContain("face--waiting");
  });

  it("renders a team as the users icon on a rounded square", () => {
    const wrapper = mount(PRismFace, {
      props: {
        state: makeTestReviewerState("acme/platform", "approved", { kind: "team" }),
      },
    });
    expect(wrapper.find(".face__team").exists()).toBe(true);
    expect(wrapper.findComponent(PRismAvatar).exists()).toBe(false);
  });

  it.each([
    ["pending", null],
    ["dismissed", null],
    ["approved", "face__mark--go"],
    ["changes_requested", "face__mark--stop"],
    ["commented", "face__mark"],
  ] as const)("draws the badge for %s", (progress, badgeClass) => {
    const state = makeTestReviewerState("ada", progress);
    const wrapper = mount(PRismFace, { props: { state } });
    if (badgeClass === null) {
      expect(wrapper.find(".face__mark").exists()).toBe(false);
    } else {
      expect(wrapper.get(".face__mark").classes()).toContain(badgeClass);
      expect(wrapper.get(".face__mark svg").attributes("viewBox")).toBe("0 0 24 24");
    }
    if (progress === "pending" || progress === "dismissed") {
      expect(wrapper.classes()).toContain("face--waiting");
    } else {
      expect(wrapper.classes()).not.toContain("face--waiting");
    }
  });

  it("rings your own face", () => {
    const wrapper = mount(PRismFace, {
      props: { state: makeTestReviewerState("me", "approved", { isYou: true }) },
    });
    expect(wrapper.classes()).toContain("face--you");
  });
});
