import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismEmpty from "./PRismEmpty.vue";

describe("PRismEmpty", () => {
  it("shows its title without a text when none is given", () => {
    const wrapper = mount(PRismEmpty, { props: { title: "Nothing matches" } });
    expect(wrapper.get(".empty__title").text()).toBe("Nothing matches");
    expect(wrapper.find(".empty__text").exists()).toBe(false);
  });

  it("shows its title and text and a button in its slot", () => {
    const wrapper = mount(PRismEmpty, {
      props: {
        title: "No open pull requests",
        text: "The ones you write, review or are mentioned in show up here.",
      },
      slots: { default: '<button type="button">Clear the search</button>' },
    });
    expect(wrapper.get(".empty__title").text()).toBe("No open pull requests");
    expect(wrapper.get(".empty__text").text()).toBe(
      "The ones you write, review or are mentioned in show up here.",
    );
    expect(wrapper.get("button").text()).toBe("Clear the search");
    expect(wrapper.emitted()).toEqual({});
  });
});
