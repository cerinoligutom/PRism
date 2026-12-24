import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { StateKind } from "@/lib/signals";
import PRismState from "./PRismState.vue";

describe("PRismState", () => {
  it.each<[StateKind, string, string]>([
    ["open", "Open", "tone--go"],
    ["draft", "Draft", "tone--quiet"],
    ["queued", "Queued", "tone--moving"],
    ["merged", "Merged", "tone--merged"],
    ["closed", "Closed", "tone--stop"],
  ])("names and colours %s", (kind, word, tone) => {
    const icon = mount(PRismState, { props: { kind } });
    expect(icon.attributes("role")).toBe("img");
    expect(icon.attributes("aria-label")).toBe(word);
    expect(icon.classes()).toContain(tone);
    expect(icon.text()).toBe("");

    const label = mount(PRismState, { props: { kind, look: "label" } });
    expect(label.text()).toBe(word);
    expect(label.classes()).toContain(tone);
    expect(label.find("svg").exists()).toBe(true);
  });
});
