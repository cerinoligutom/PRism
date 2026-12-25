import { mount } from "@vue/test-utils";
import { Timer } from "@lucide/vue";
import { describe, expect, it } from "vitest";

import PRismStat from "./PRismStat.vue";

const PROPS = { icon: Timer, tone: "merged", label: "Time to merge", value: "1d" } as const;

describe("PRismStat", () => {
  it("shows the value with its smaller unit and a note", () => {
    const wrapper = mount(PRismStat, { props: { ...PROPS, rest: "4h" }, slots: { default: "from 1d 10h" } });
    expect(wrapper.get(".stat__label").text()).toBe("Time to merge");
    expect(wrapper.get(".stat__value").element.textContent).toBe("1d 4h");
    expect(wrapper.get(".stat__rest").element.textContent).toBe(" 4h");
    expect(wrapper.get(".stat__note").text()).toBe("from 1d 10h");
    expect(wrapper.classes()).toContain("tone--merged");
  });

  it("puts a percent sign right behind its number", () => {
    const wrapper = mount(PRismStat, { props: { ...PROPS, value: "78", rest: "%" } });
    expect(wrapper.get(".stat__value").element.textContent).toBe("78%");
  });

  it("has neither a unit nor a note without them", () => {
    const wrapper = mount(PRismStat, { props: PROPS });
    expect(wrapper.find(".stat__rest").exists()).toBe(false);
    expect(wrapper.find(".stat__note").exists()).toBe(false);
  });
});
