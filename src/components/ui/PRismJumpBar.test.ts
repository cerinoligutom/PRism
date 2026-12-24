import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismJumpBar from "./PRismJumpBar.vue";

describe("PRismJumpBar", () => {
  const links = [
    { id: "a", label: "A row", ariaLabel: null },
    { id: "b", label: "State", ariaLabel: "State of the pull request" },
  ];

  it("renders the navigation with its label and links", () => {
    const wrapper = mount(PRismJumpBar, {
      props: { links, active: "a", label: "Parts of this page" },
    });
    const nav = wrapper.get("nav.jump");
    expect(nav.attributes("aria-label")).toBe("Parts of this page");
    const anchors = wrapper.findAll("a");
    expect(anchors.map((item) => item.text())).toEqual(["A row", "State"]);
    expect(anchors[0]?.classes()).toContain("on");
    expect(anchors[0]?.attributes("aria-current")).toBe("location");
    expect(anchors[1]?.classes()).not.toContain("on");
    expect(anchors[1]?.attributes("aria-current")).toBeUndefined();
    expect(anchors[1]?.attributes("aria-label")).toBe("State of the pull request");
    expect(anchors[0]?.attributes("href")).toBe("#a");
  });

  it("emits jump with the id that was clicked", async () => {
    const wrapper = mount(PRismJumpBar, {
      props: { links, active: null, label: "Parts" },
    });
    await wrapper.findAll("a")[1]?.trigger("click");
    expect(wrapper.emitted("jump")).toEqual([["b"]]);
  });

  it("puts the slot after each link's text", () => {
    const wrapper = mount(PRismJumpBar, {
      props: { links, active: null, label: "Parts" },
      slots: {
        default: '<template #default="{ link }"><span class="n">n-{{ link.id }}</span></template>',
      },
    });
    expect(wrapper.findAll("a")[0]?.find(".n").text()).toBe("n-a");
    expect(wrapper.findAll("a")[1]?.find(".n").text()).toBe("n-b");
  });
});
