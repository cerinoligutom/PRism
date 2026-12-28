import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it } from "vitest";
import { nextTick } from "vue";

import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useAppearanceStore } from "@/stores/appearance";
import AppearancePanel from "./AppearancePanel.vue";

describe("AppearancePanel", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    window.localStorage.clear();
    delete document.documentElement.dataset.theme;
    delete document.documentElement.dataset.density;
    delete document.documentElement.dataset.textSize;
    document.documentElement.style.removeProperty("--accent-h");
    document.documentElement.style.removeProperty("--accent-c");
  });

  async function setup() {
    const pinia = createPinia();
    setActivePinia(pinia);
    const appearance = useAppearanceStore();
    appearance.hydrate();
    const wrapper = mount(AppearancePanel, { global: { plugins: [pinia] } });
    return { wrapper, appearance };
  }

  it("puts the ring on a preset only when hue and chroma both match", async () => {
    const { wrapper, appearance } = await setup();
    expect(wrapper.findAll(".swatch--on")).toHaveLength(1);
    expect(wrapper.get(".swatch--on").attributes("aria-label")).toBe("Magenta accent");
    expect(wrapper.get(".swatch--on").attributes("aria-checked")).toBe("true");

    appearance.setAccent({ h: 320, c: 0.2 });
    await nextTick();
    expect(wrapper.findAll(".swatch--on")).toHaveLength(0);

    appearance.setAccent({ h: 241, c: 0.12 });
    await nextTick();
    expect(wrapper.findAll(".swatch--on")).toHaveLength(0);

    const blue = wrapper.get('button[aria-label="Blue accent"]');
    await blue.trigger("click");
    expect(appearance.accent).toEqual({ h: 240, c: 0.12 });
    expect(wrapper.get(".swatch--on").attributes("aria-label")).toBe("Blue accent");
  });

  it("names every preset in a tooltip", async () => {
    const { wrapper } = await setup();
    const tooltips = wrapper.findAllComponents(PRismTooltip);
    expect(tooltips.map((tooltip) => tooltip.props("text"))).toEqual([
      "Magenta",
      "Violet",
      "Blue",
      "Green",
      "Amber",
      "Red",
    ]);
  });

  it("changes theme and density through the segmented choices", async () => {
    const { wrapper, appearance } = await setup();
    const light = wrapper.findAll('[role="radio"]').find((item) =>
      item.text().includes("Light"),
    );
    await light?.trigger("click");
    await nextTick();
    expect(appearance.mode).toBe("light");
    expect(document.documentElement.dataset.theme).toBe("light");

    const compact = wrapper.findAll('[role="radio"]').find((item) =>
      item.text().includes("Compact"),
    );
    await compact?.trigger("click");
    await nextTick();
    expect(appearance.density).toBe("compact");
    expect(document.documentElement.dataset.density).toBe("compact");
  });

  it("moves the hue with the keyboard", async () => {
    const { wrapper, appearance } = await setup();
    const thumb = wrapper.get('[role="slider"]');
    await thumb.trigger("keydown", { key: "ArrowRight" });
    await nextTick();
    expect(appearance.accent.h).toBe(321);
    await thumb.trigger("keydown", { key: "Home" });
    await nextTick();
    expect(appearance.accent.h).toBe(0);
    await thumb.trigger("keydown", { key: "End" });
    await nextTick();
    expect(appearance.accent.h).toBe(359);
  });

  it("changes the text size through the segmented choices", async () => {
    const { wrapper, appearance } = await setup();
    const extraLarge = wrapper.findAll('[role="radio"]').find((item) =>
      item.text().includes("Extra large"),
    );
    await extraLarge?.trigger("click");
    await nextTick();
    expect(appearance.textSize).toBe("extra-large");
    expect(document.documentElement.dataset.textSize).toBe("extra-large");
  });

  it("previews a hue while moving without saving until the commit", async () => {
    const { appearance } = await setup();
    appearance.setAccent({ h: 320, c: 0.14 });
    await nextTick();
    appearance.previewAccentHue(100);
    expect(document.documentElement.style.getPropertyValue("--accent-h")).toBe("100");
    const stored: unknown = JSON.parse(
      window.localStorage.getItem("prism:appearance:v1") ?? "{}",
    );
    expect(stored).toMatchObject({ accent: { h: 320, c: 0.14 } });
    appearance.setAccentHue(100);
    await nextTick();
    const committed: unknown = JSON.parse(
      window.localStorage.getItem("prism:appearance:v1") ?? "{}",
    );
    expect(committed).toMatchObject({ accent: { h: 100, c: 0.14 } });
  });
});
