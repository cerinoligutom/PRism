import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import { SECTION_ORDER } from "@/lib/sections";
import SectionIcon from "./SectionIcon.vue";

describe("SectionIcon", () => {
  it("draws a different icon for every section", () => {
    const drawings = SECTION_ORDER.map((section) => mount(SectionIcon, { props: { section } }).element.innerHTML);
    expect(new Set(drawings).size).toBe(SECTION_ORDER.length);
  });

  it("takes the colour of its section", () => {
    expect(mount(SectionIcon, { props: { section: "needs_action" } }).classes()).toContain("tone--stop");
  });
});
