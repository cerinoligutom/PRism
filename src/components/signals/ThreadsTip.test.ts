import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import ThreadsTip from "./ThreadsTip.vue";

const threads = (needs_you: number, open: number, resolved: number) => ({ needs_you, open, resolved });

describe("ThreadsTip", () => {
  it("lists the total quietly and one line for each kind that is not zero", () => {
    const wrapper = mount(ThreadsTip, { props: { threads: threads(3, 2, 7) } });
    expect(wrapper.get(".tip-grid__quiet").text()).toBe("12 threads");
    expect(wrapper.findAll(".tip-grid__text").map((item) => item.text())).toEqual([
      "3 need you",
      "2 open",
      "7 resolved",
    ]);
    expect(wrapper.findAll(".tip-swatch")).toHaveLength(3);
  });

  it("uses thread for one thread", () => {
    const wrapper = mount(ThreadsTip, { props: { threads: threads(1, 0, 0) } });
    expect(wrapper.get(".tip-grid__quiet").text()).toBe("1 thread");
    expect(wrapper.findAll(".tip-grid__text").map((item) => item.text())).toEqual(["1 needs you"]);
  });

  it("leaves out zero kinds", () => {
    const wrapper = mount(ThreadsTip, { props: { threads: threads(0, 2, 1) } });
    expect(wrapper.get(".tip-grid__quiet").text()).toBe("3 threads");
    expect(wrapper.findAll(".tip-grid__text").map((item) => item.text())).toEqual(["2 open", "1 resolved"]);
    expect(wrapper.findAll(".tip-swatch")).toHaveLength(2);
  });

  it.each([
    [threads(0, 0, 1), "The only thread is resolved"],
    [threads(0, 0, 9), "All 9 threads are resolved"],
  ] as const)("shows one sentence when everything is resolved", (counts, sentence) => {
    const wrapper = mount(ThreadsTip, { props: { threads: counts } });
    expect(wrapper.find(".tip-grid__quiet").exists()).toBe(false);
    expect(wrapper.findAll(".tip-grid__text").map((item) => item.text())).toEqual([sentence]);
    expect(wrapper.find(".tip-swatch--resolved").exists()).toBe(true);
  });

  it("has no lines when there are no threads", () => {
    const wrapper = mount(ThreadsTip, { props: { threads: threads(0, 0, 0) } });
    expect(wrapper.text()).toBe("");
  });
});
