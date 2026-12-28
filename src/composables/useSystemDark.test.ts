import { mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h, type Ref } from "vue";

import { useSystemDark } from "./useSystemDark";

let systemDark = true;
let dark: Readonly<Ref<boolean>> | undefined;
let host: { unmount: () => void } | undefined;
let parentDocument: Document;

function setup(): Readonly<Ref<boolean>> {
  const Host = defineComponent({
    setup() {
      dark = useSystemDark();
      return () => h("div");
    },
  });
  host = mount(Host);
  if (dark === undefined) throw new Error("useSystemDark didn't run");
  return dark;
}

function setParent(value: unknown): void {
  Object.defineProperty(window, "parent", { configurable: true, value });
}

function inFrame(theme?: "light" | "dark"): Document {
  parentDocument = document.implementation.createHTMLDocument("website");
  if (theme !== undefined) parentDocument.documentElement.dataset.theme = theme;
  setParent({ document: parentDocument });
  return parentDocument;
}

describe("useSystemDark", () => {
  beforeEach(() => {
    systemDark = true;
    dark = undefined;
    vi.spyOn(window, "matchMedia").mockImplementation(
      (query) =>
        ({
          matches: systemDark && !query.includes("light"),
          media: query,
          onchange: null,
          addEventListener: () => undefined,
          removeEventListener: () => undefined,
          addListener: () => undefined,
          removeListener: () => undefined,
          dispatchEvent: () => false,
        }) as MediaQueryList,
    );
    setParent(window);
  });

  afterEach(() => {
    host?.unmount();
    host = undefined;
    setParent(window);
    vi.unstubAllEnvs();
    vi.restoreAllMocks();
  });

  it("uses the system when it isn't in the demo", () => {
    vi.stubEnv("MODE", "production");
    inFrame("light");
    expect(setup().value).toBe(true);
    host?.unmount();
    host = undefined;
    systemDark = false;
    expect(setup().value).toBe(false);
  });

  it("uses the system in the demo when there's no frame around it", () => {
    vi.stubEnv("MODE", "demo");
    setParent(window);
    expect(setup().value).toBe(true);
    host?.unmount();
    host = undefined;
    systemDark = false;
    expect(setup().value).toBe(false);
  });

  it("uses the system in a frame with no choice", () => {
    vi.stubEnv("MODE", "demo");
    inFrame();
    expect(setup().value).toBe(true);
    host?.unmount();
    host = undefined;
    systemDark = false;
    const frame = inFrame();
    expect(setup().value).toBe(false);
    expect(frame.documentElement.dataset.theme).toBeUndefined();
  });

  it.each([
    ["dark", true],
    ["light", false],
  ] as const)("follows the website's %s choice in a frame", (theme, expected) => {
    vi.stubEnv("MODE", "demo");
    systemDark = !expected;
    inFrame(theme);
    expect(setup().value).toBe(expected);
  });

  it("follows a choice that changes in the website around it", async () => {
    vi.stubEnv("MODE", "demo");
    systemDark = false;
    inFrame("light");
    const theme = setup();
    expect(theme.value).toBe(false);
    parentDocument.documentElement.dataset.theme = "dark";
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(theme.value).toBe(true);
    delete parentDocument.documentElement.dataset.theme;
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(theme.value).toBe(false);
  });

  it("falls back to the system when the page around it may not be read", () => {
    vi.stubEnv("MODE", "demo");
    systemDark = true;
    setParent({
      get document(): Document {
        throw new DOMException("Blocked", "SecurityError");
      },
    });
    expect(() => setup()).not.toThrow();
    expect(dark?.value).toBe(true);
  });
});
