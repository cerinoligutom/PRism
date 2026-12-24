import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismProgress from "./PRismProgress.vue";

describe("PRismProgress", () => {
  it("shows a labelled progress bar with its value and default tone", () => {
    const wrapper = mount(PRismProgress, {
      props: { value: 12, max: 30, label: "Loading pull requests: 12 of 30" },
    });
    const bar = wrapper.get('[role="progressbar"]');
    expect(bar.attributes("aria-label")).toBe("Loading pull requests: 12 of 30");
    expect(bar.attributes("aria-valuemin")).toBe("0");
    expect(bar.attributes("aria-valuemax")).toBe("30");
    expect(bar.attributes("aria-valuenow")).toBe("12");
    const fill = bar.get("i");
    expect(fill.classes()).toContain("progress__bar--accent");
    expect(fill.attributes("style")).toContain("width: 40%");
    expect(wrapper.emitted()).toEqual({});
  });

  it("uses the ok and warning tones", () => {
    const ok = mount(PRismProgress, {
      props: { value: 94, max: 100, label: "GitHub allowance", tone: "ok" },
    });
    expect(ok.get("i").classes()).toContain("progress__bar--ok");
    const warning = mount(PRismProgress, {
      props: { value: 4, max: 100, label: "GitHub allowance", tone: "warning" },
    });
    expect(warning.get("i").classes()).toContain("progress__bar--warning");
    expect(warning.get("i").attributes("style")).toContain("width: 4%");
  });

  it("keeps the bar between empty and full", () => {
    const empty = mount(PRismProgress, { props: { value: 3, max: 0, label: "Empty" } });
    expect(empty.get("i").attributes("style")).toContain("width: 0%");
    const full = mount(PRismProgress, { props: { value: 8, max: 4, label: "Full" } });
    expect(full.get("i").attributes("style")).toContain("width: 100%");
  });
});
