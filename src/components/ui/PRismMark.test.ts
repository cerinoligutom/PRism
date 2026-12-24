import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { MarkKind } from "@/lib/signals";
import PRismMark from "./PRismMark.vue";

describe("PRismMark", () => {
  it.each<MarkKind>(["stop", "go", "almost", "conflicts", "queued", "merged", "review", "draft", "closed"])(
    "draws %s",
    (kind) => {
      const wrapper = mount(PRismMark, { props: { kind } });
      expect(wrapper.classes()).toContain(`mark--${kind}`);
      expect(wrapper.find("svg").exists()).toBe(true);
    },
  );

  it("cuts the sign out of the conflict triangle", () => {
    const wrapper = mount(PRismMark, { props: { kind: "conflicts" } });
    const [body, ...signs] = wrapper.findAll("path");
    expect(body?.attributes("fill")).toBe("currentColor");
    expect(signs.map((sign) => sign.attributes("stroke"))).toEqual(["var(--bg-1)", "var(--bg-1)"]);
  });

  it("is hidden from screen readers without a label", () => {
    const wrapper = mount(PRismMark, { props: { kind: "stop" } });
    expect(wrapper.attributes("aria-hidden")).toBe("true");
    expect(wrapper.attributes("role")).toBeUndefined();
    expect(wrapper.attributes("aria-label")).toBeUndefined();
  });

  it("uses role img and its label when labelled", () => {
    const wrapper = mount(PRismMark, { props: { kind: "stop", label: "Changes requested" } });
    expect(wrapper.attributes("role")).toBe("img");
    expect(wrapper.attributes("aria-label")).toBe("Changes requested");
    expect(wrapper.attributes("aria-hidden")).toBeUndefined();
  });

  it.each([16, 14, 12] as const)("comes in %i pixels", (size) => {
    const wrapper = mount(PRismMark, { props: { kind: "stop", size } });
    expect(wrapper.classes()).toContain(`mark--${size}`);
  });
});
