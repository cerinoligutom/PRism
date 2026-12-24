import { nextTick } from "vue";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { useAppearanceStore } from "./appearance";

const backendMock = vi.hoisted(() => ({
  setTheme: vi.fn<(theme: "system" | "light" | "dark") => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const STORAGE_KEY = "prism:appearance:v1";

describe("appearance store", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.clearAllMocks();
    backendMock.setTheme.mockResolvedValue(undefined);
    window.localStorage.clear();
    delete document.documentElement.dataset.theme;
    delete document.documentElement.dataset.density;
    document.documentElement.style.removeProperty("--accent-h");
    document.documentElement.style.removeProperty("--accent-c");
  });

  afterEach(() => {
    window.localStorage.clear();
  });

  it("hydrates saved theme, accent and density onto the document", () => {
    window.localStorage.setItem(
      STORAGE_KEY,
      JSON.stringify({ mode: "dark", density: "compact", accent: { h: 270, c: 0.18 } }),
    );
    const store = useAppearanceStore();
    store.hydrate();
    expect(store.mode).toBe("dark");
    expect(backendMock.setTheme).toHaveBeenCalledWith("dark");
    expect(store.density).toBe("compact");
    expect(store.accent).toEqual({ h: 270, c: 0.18 });
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(document.documentElement.dataset.density).toBe("compact");
    expect(document.documentElement.style.getPropertyValue("--accent-h")).toBe("270");
    expect(document.documentElement.style.getPropertyValue("--accent-c")).toBe("0.18");
  });

  it("maps version 1's tight and roomy densities to compact and comfortable", () => {
    window.localStorage.setItem(
      STORAGE_KEY,
      JSON.stringify({
        mode: "light",
        density: "tight",
        accent: { h: 320, c: 0.14 },
        prDetailSurface: "route",
        accountScope: 2,
      }),
    );
    const store = useAppearanceStore();
    store.hydrate();
    expect(store.density).toBe("compact");
    const persisted: unknown = JSON.parse(window.localStorage.getItem(STORAGE_KEY) ?? "{}");
    expect(persisted).toEqual({
      mode: "light",
      density: "compact",
      accent: { h: 320, c: 0.14 },
    });

    window.localStorage.setItem(
      STORAGE_KEY,
      JSON.stringify({ mode: "dark", density: "roomy", accent: { h: 320, c: 0.14 } }),
    );
    store.hydrate();
    expect(store.density).toBe("comfortable");
  });

  it("falls back to defaults for missing or broken storage", () => {
    window.localStorage.setItem(STORAGE_KEY, "{not json");
    const store = useAppearanceStore();
    store.hydrate();
    expect(store.mode).toBe("system");
    expect(store.density).toBe("comfortable");
    expect(store.accent).toEqual({ h: 320, c: 0.14 });
  });

  it("persists and applies changes, clamping the accent hue", async () => {
    const store = useAppearanceStore();
    store.hydrate();
    store.setMode("light");
    store.setDensity("compact");
    store.setAccentHue(-10);
    await nextTick();
    expect(store.accent.h).toBe(350);
    expect(backendMock.setTheme).toHaveBeenLastCalledWith("light");
    expect(document.documentElement.dataset.theme).toBe("light");
    expect(document.documentElement.dataset.density).toBe("compact");
    const persisted: unknown = JSON.parse(window.localStorage.getItem(STORAGE_KEY) ?? "{}");
    expect(persisted).toEqual({
      mode: "light",
      density: "compact",
      accent: { h: 350, c: 0.14 },
    });
  });

  it("sets a whole accent", () => {
    const store = useAppearanceStore();
    store.setAccent({ h: 500, c: 0.2 });
    expect(store.accent).toEqual({ h: 140, c: 0.2 });
  });

  it("ignores a failed window theme update because the page is already right", async () => {
    const store = useAppearanceStore();
    backendMock.setTheme.mockRejectedValueOnce(new Error("no window"));
    store.hydrate();
    await nextTick();
    await Promise.resolve();
    expect(backendMock.setTheme).toHaveBeenCalledWith("system");

    backendMock.setTheme.mockResolvedValueOnce(undefined);
    store.setMode("dark");
    await nextTick();
    expect(backendMock.setTheme).toHaveBeenLastCalledWith("dark");
    expect(document.documentElement.dataset.theme).toBe("dark");
  });
});
