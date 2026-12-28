import { flushPromises, mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h } from "vue";

import { useTheme } from "./useTheme";

type Result = ReturnType<typeof useTheme>;
type Start = (options: { update?: () => unknown; types?: string[] }) => {
  ready: Promise<void>;
  finished: Promise<void>;
  updateCallbackDone: Promise<void>;
};

let result: Result | undefined;
let host: { unmount: () => void } | undefined;
let systemLight = false;
let lessMotion = false;

function setMatchMedia(): void {
  vi.spyOn(window, "matchMedia").mockImplementation(
    (query) =>
      ({
        matches: query.includes("light") ? systemLight : query.includes("reduce") ? lessMotion : false,
      }) as MediaQueryList,
  );
}

function setup(): Result {
  const Host = defineComponent({
    setup() {
      result = useTheme();
      return () => h("div");
    },
  });
  host = mount(Host);
  if (result === undefined) throw new Error("useTheme didn't run");
  return result;
}

function allowFade(): ReturnType<typeof vi.fn<Start>> {
  class FakeViewTransition {}
  Object.defineProperty(FakeViewTransition.prototype, "types", {
    configurable: true,
    value: new Set<string>(),
  });
  vi.stubGlobal("ViewTransition", FakeViewTransition);
  const start = vi.fn<Start>((options) => {
    const updateCallbackDone = Promise.resolve().then(() => {
      options.update?.();
    });
    return { ready: Promise.resolve(), finished: Promise.resolve(), updateCallbackDone };
  });
  Object.defineProperty(document, "startViewTransition", { configurable: true, value: start });
  return start;
}

function makeShot(top: number, decode: () => Promise<void>) {
  const shot = document.createElement("div");
  shot.className = "shot";
  const dark = document.createElement("img");
  dark.className = "shot__image--dark";
  dark.decode = vi.fn(() => Promise.resolve());
  const light = document.createElement("img");
  light.className = "shot__image--light";
  light.decode = vi.fn(decode);
  shot.append(dark, light);
  shot.getBoundingClientRect = () =>
    ({
      top,
      bottom: top + 100,
      left: 0,
      right: 100,
      width: 100,
      height: 100,
      x: 0,
      y: top,
      toJSON: () => ({}),
    }) as DOMRect;
  document.body.append(shot);
  return { dark, light };
}

describe("useTheme", () => {
  beforeEach(() => {
    result = undefined;
    systemLight = false;
    lessMotion = false;
    setMatchMedia();
    window.localStorage.clear();
    document.body.innerHTML = "";
    delete document.documentElement.dataset.theme;
    Reflect.deleteProperty(document, "startViewTransition");
    Reflect.deleteProperty(globalThis, "ViewTransition");
  });

  afterEach(() => {
    host?.unmount();
    host = undefined;
    document.body.innerHTML = "";
    delete document.documentElement.dataset.theme;
    Reflect.deleteProperty(document, "startViewTransition");
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
    window.localStorage.clear();
    vi.useRealTimers();
  });

  it("starts as system and takes over what setup.js put on the page", () => {
    const first = setup();
    expect(first.theme.value).toBe("system");
    host?.unmount();
    host = undefined;

    document.documentElement.dataset.theme = "light";
    const chosen = setup();
    expect(chosen.theme.value).toBe("light");
  });

  it("has one theme for the header and the phone's menu", () => {
    const chooser = setup();
    const first = host;
    const other = setup();
    expect(other.theme).toBe(chooser.theme);
    first?.unmount();
  });

  it("keeps a choice in storage and removes it for system", async () => {
    const chooser = setup();
    await chooser.choose("light");
    expect(window.localStorage.getItem("prism:website:theme")).toBe("light");
    expect(chooser.theme.value).toBe("light");
    expect(document.documentElement.dataset.theme).toBe("light");

    await chooser.choose("system");
    expect(window.localStorage.getItem("prism:website:theme")).toBeNull();
    expect(chooser.theme.value).toBe("system");
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);
  });

  it("changes only the attribute when the page looks the same", async () => {
    const start = allowFade();
    const chooser = setup();
    await chooser.choose("dark");
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(start).not.toHaveBeenCalled();

    await chooser.choose("system");
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);
    expect(start).not.toHaveBeenCalled();

    host?.unmount();
    host = undefined;
    systemLight = true;
    const lit = setup();
    await lit.choose("light");
    expect(document.documentElement.dataset.theme).toBe("light");
    expect(start).not.toHaveBeenCalled();
  });

  it("waits for the hidden pictures that are on screen before changing the page", async () => {
    let finish = (): void => undefined;
    const shown = makeShot(10, () => new Promise<void>((resolve) => (finish = resolve)));
    makeShot(2000, () => Promise.resolve());
    const chooser = setup();

    const choosing = chooser.choose("light");
    expect(chooser.theme.value).toBe("light");
    expect(shown.light.loading).toBe("eager");
    expect(shown.light.decode).toHaveBeenCalled();
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);

    finish();
    await choosing;
    await flushPromises();
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("doesn't wait forever for pictures, and survives a broken one", async () => {
    vi.useFakeTimers();
    makeShot(10, () => new Promise<void>(() => undefined));
    const chooser = setup();
    const choosing = chooser.choose("light");
    await vi.advanceTimersByTimeAsync(300);
    await choosing;
    await flushPromises();
    expect(document.documentElement.dataset.theme).toBe("light");

    vi.useRealTimers();
    document.body.innerHTML = "";
    makeShot(10, () => Promise.reject(new Error("no picture")));
    await chooser.choose("dark");
    await flushPromises();
    expect(document.documentElement.dataset.theme).toBe("dark");
  });

  it("lets a second choice made in the meantime win", async () => {
    let finish = (): void => undefined;
    makeShot(10, () => new Promise<void>((resolve) => (finish = resolve)));
    const chooser = setup();
    const first = chooser.choose("light");
    const second = chooser.choose("dark");
    finish();
    await second;
    await first;
    expect(chooser.theme.value).toBe("dark");
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(window.localStorage.getItem("prism:website:theme")).toBe("dark");
  });

  it("fades the whole page as a theme change when motion and types are allowed", async () => {
    const start = allowFade();
    const chooser = setup();
    await chooser.choose("light");
    await flushPromises();
    expect(start).toHaveBeenCalledTimes(1);
    expect(start.mock.calls[0]?.[0]?.types).toEqual(["theme"]);
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("doesn't put an older choice back when its transition updates late", async () => {
    systemLight = true;
    let update: (() => unknown) | undefined;
    const start = allowFade();
    start.mockImplementation((options) => {
      update = options.update;
      return { ready: Promise.resolve(), finished: Promise.resolve(), updateCallbackDone: Promise.resolve() };
    });
    const chooser = setup();
    await chooser.choose("dark");
    await chooser.choose("system");
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);
    update?.();
    expect(chooser.theme.value).toBe("system");
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);
  });

  it("doesn't fade when less motion is wanted", async () => {
    const start = allowFade();
    lessMotion = true;
    const chooser = setup();
    await chooser.choose("light");
    expect(start).not.toHaveBeenCalled();
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("doesn't fade when the browser has no view transition types", async () => {
    class FakeViewTransition {}
    vi.stubGlobal("ViewTransition", FakeViewTransition);
    const start = vi.fn<Start>();
    Object.defineProperty(document, "startViewTransition", { configurable: true, value: start });
    const chooser = setup();
    await chooser.choose("light");
    expect(start).not.toHaveBeenCalled();
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("leaves no unhandled rejection when the browser skips the transition", async () => {
    const start = allowFade();
    start.mockImplementation((options) => {
      options.update?.();
      return { ready: Promise.reject(new Error("skipped")), finished: Promise.resolve(), updateCallbackDone: Promise.resolve() };
    });
    const chooser = setup();
    await chooser.choose("light");
    await flushPromises();
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("applies another tab's choice without a fade", () => {
    const start = allowFade();
    const chooser = setup();
    window.dispatchEvent(new StorageEvent("storage", { key: "prism:website:theme", newValue: "light" }));
    expect(chooser.theme.value).toBe("light");
    expect(document.documentElement.dataset.theme).toBe("light");
    expect(start).not.toHaveBeenCalled();

    window.dispatchEvent(new StorageEvent("storage", { key: null, newValue: null }));
    expect(chooser.theme.value).toBe("system");
    expect(document.documentElement.hasAttribute("data-theme")).toBe(false);

    window.dispatchEvent(new StorageEvent("storage", { key: "other", newValue: "dark" }));
    expect(chooser.theme.value).toBe("system");
  });

  it("holds the choice until the page closes when storage throws", async () => {
    vi.spyOn(window, "localStorage", "get").mockImplementation(() => {
      throw new DOMException("Storage is not available", "SecurityError");
    });
    const chooser = setup();
    await chooser.choose("light");
    expect(chooser.theme.value).toBe("light");
    expect(document.documentElement.dataset.theme).toBe("light");
  });
});
