import { afterEach, describe, expect, it, vi } from "vitest";

import { rem, textScale } from "./rem";

describe("rem", () => {
  afterEach(() => {
    document.documentElement.style.removeProperty("font-size");
    vi.restoreAllMocks();
  });

  it.each([
    [16, "1rem"],
    [8, "0.5rem"],
    [26, "1.625rem"],
    [400, "25rem"],
  ])("writes %s default pixels as %s", (pixels, expected) => {
    expect(rem(pixels)).toBe(expected);
  });

  it("reads the scale from the root's font size", () => {
    document.documentElement.style.fontSize = "16px";
    expect(textScale()).toBe(1);
    document.documentElement.style.fontSize = "18px";
    expect(textScale()).toBe(1.125);
    document.documentElement.style.fontSize = "20px";
    expect(textScale()).toBe(1.25);
  });

  it("falls back to 1 when the root's font size isn't a positive number", () => {
    document.documentElement.style.fontSize = "0px";
    expect(textScale()).toBe(1);
    vi.spyOn(globalThis, "getComputedStyle").mockReturnValue({
      fontSize: "not a size",
    } as CSSStyleDeclaration);
    expect(textScale()).toBe(1);
  });

  it("falls back to 1 when there's no document", () => {
    vi.stubGlobal("document", undefined);
    expect(textScale()).toBe(1);
    vi.unstubAllGlobals();
  });
});
