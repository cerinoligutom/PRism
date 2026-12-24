import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import { DAY, HOUR } from "@/lib/format";
import PRismAge from "./PRismAge.vue";
import PRismTooltip from "./PRismTooltip.vue";

const NOW = 1_000_000;

describe("PRismAge", () => {
  it("shows a young time quietly without a clock", () => {
    const wrapper = mount(PRismAge, { props: { at: NOW - 4 * HOUR, now: NOW } });
    expect(wrapper.text()).toBe("4h");
    expect(wrapper.classes()).not.toContain("age--old");
    expect(wrapper.find(".age__clock").exists()).toBe(false);
    expect(wrapper.find(".sr-only").exists()).toBe(false);
  });

  it("adds ago in sentences", () => {
    expect(mount(PRismAge, { props: { at: NOW - 4 * HOUR, now: NOW, ago: true } }).text()).toBe("4h ago");
  });

  it("turns amber with a clock and screen reader text after a week", () => {
    const wrapper = mount(PRismAge, { props: { at: NOW - 8 * DAY, now: NOW, ago: true } });
    expect(wrapper.classes()).toContain("age--old");
    expect(wrapper.classes()).toContain("age--sentence");
    expect(wrapper.find(".age__clock").exists()).toBe(true);
    expect(wrapper.text()).toBe("1w ago, more than a week");
    expect(wrapper.get(".sr-only").text()).toBe(", more than a week");
  });

  it("never turns amber when over is set", () => {
    const wrapper = mount(PRismAge, { props: { at: NOW - 8 * DAY, now: NOW, over: true } });
    expect(wrapper.classes()).not.toContain("age--old");
    expect(wrapper.find(".age__clock").exists()).toBe(false);
    expect(wrapper.text()).toBe("1w");
  });

  it("enables its own tooltip only when active", () => {
    const off = mount(PRismAge, { props: { at: NOW - HOUR, now: NOW } });
    const on = mount(PRismAge, { props: { at: NOW - HOUR, now: NOW, active: true } });
    expect(off.findComponent(PRismTooltip).props("disabled")).toBe(true);
    expect(on.findComponent(PRismTooltip).props("disabled")).toBe(false);
  });
});
