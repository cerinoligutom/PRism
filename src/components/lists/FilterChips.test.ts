import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import FilterChips from "./FilterChips.vue";

describe("FilterChips", () => {
  it("shows the five tokens as chips", () => {
    const wrapper = mount(FilterChips, { props: { query: "" } });
    expect(wrapper.findAll("button.chip").map((chip) => chip.text())).toEqual([
      "Failing",
      "Unresolved",
      "Draft",
      "Unassigned",
      "Stale",
    ]);
    expect(wrapper.find('[aria-label="Failing (is:failing)"]').exists()).toBe(true);
    expect(wrapper.findAll("button.chip").every((chip) => chip.attributes("aria-pressed") === "false")).toBe(true);
  });

  it("adds and removes the token from the query", async () => {
    const wrapper = mount(FilterChips, { props: { query: "repo:web" } });
    await wrapper.get('[aria-label="Failing (is:failing)"]').trigger("click");
    expect(wrapper.emitted("update:query")?.[0]).toEqual(["repo:web is:failing"]);

    await wrapper.setProps({ query: "repo:web is:failing" });
    const chip = wrapper.get('[aria-label="Failing (is:failing)"]');
    expect(chip.attributes("aria-pressed")).toBe("true");
    expect(chip.classes()).toContain("active");
    await chip.trigger("click");
    expect(wrapper.emitted("update:query")?.[1]).toEqual(["repo:web"]);
  });
});
