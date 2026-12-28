import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const SOURCE = readFileSync(resolve(process.cwd(), "website/.vitepress/setup.js"), "utf8");

function runSetup(): void {
  Function(SOURCE)();
}

describe("setup.js", () => {
  beforeEach(() => {
    window.localStorage.clear();
    const html = document.documentElement;
    html.removeAttribute("data-js");
    html.removeAttribute("data-os");
    html.removeAttribute("data-theme");
    Object.defineProperty(window.navigator, "platform", { configurable: true, value: "MacIntel" });
    Object.defineProperty(window.navigator, "maxTouchPoints", { configurable: true, value: 0 });
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("keeps no theme on the page when none was chosen", () => {
    runSetup();
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);
    expect(document.documentElement.dataset.js).toBe("");
    expect(document.documentElement.dataset.os).toBe("macos");
  });

  it.each(["light", "dark"])("puts %s on the page when it was chosen", (theme) => {
    window.localStorage.setItem("prism:website:theme", theme);
    runSetup();
    expect(document.documentElement.dataset.theme).toBe(theme);
  });

  it("ignores a word it doesn't know", () => {
    window.localStorage.setItem("prism:website:theme", "sepia");
    runSetup();
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);
  });

  it("runs the rest of the script when the browser keeps nothing", () => {
    setThrowingStorage();
    expect(() => runSetup()).not.toThrow();
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);
    expect(document.documentElement.dataset.js).toBe("");
    expect(document.documentElement.dataset.os).toBe("macos");
  });
});

function setThrowingStorage(): void {
  vi.spyOn(window, "localStorage", "get").mockImplementation(() => {
    throw new DOMException("Storage is not available", "SecurityError");
  });
}
