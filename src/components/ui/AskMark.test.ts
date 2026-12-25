import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import AskMark from "./AskMark.vue";

describe("AskMark", () => {
  it("is hidden from screen readers and draws the ask icon", () => {
    const wrapper = mount(AskMark, { props: { kind: "review_requested", look: "seen" } });
    expect(wrapper.attributes("aria-hidden")).toBe("true");
    expect(wrapper.find("svg").exists()).toBe(true);
  });

  it("marks a new ask solid and a seen one outlined", () => {
    const fresh = mount(AskMark, { props: { kind: "review_requested", look: "new" } });
    const seen = mount(AskMark, { props: { kind: "review_requested", look: "seen" } });
    const over = mount(AskMark, { props: { kind: "review_requested", look: "over" } });
    expect(fresh.classes()).toContain("ask-mark--new");
    expect(fresh.classes()).not.toContain("ask-mark--seen");
    expect(seen.classes()).toContain("ask-mark--seen");
    expect(seen.classes()).not.toContain("ask-mark--new");
    expect(over.classes()).toContain("ask-mark--over");
  });

  it.each([
    ["mention", "talk"],
    ["team_review", "review"],
    ["checks_failed", "stop"],
    ["ready", "go"],
  ] as const)("colours %s as %s", (kind, tone) => {
    const wrapper = mount(AskMark, { props: { kind, look: "new" } });
    expect(wrapper.classes()).toContain(`tone--${tone}`);
  });

  it("comes in two sizes", () => {
    expect(mount(AskMark, { props: { kind: "review_requested", look: "new" } }).classes()).not.toContain("ask-mark--lg");
    expect(
      mount(AskMark, { props: { kind: "review_requested", look: "new", size: 22 } }).classes(),
    ).toContain("ask-mark--lg");
  });
});
