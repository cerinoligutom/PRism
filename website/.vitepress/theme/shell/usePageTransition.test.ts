import { flushPromises, mount } from "@vue/test-utils";
import type { Router } from "vitepress";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h, reactive } from "vue";
import { usePageTransition } from "./usePageTransition";

type Update = () => Promise<void>;

let lessMotion = false;
let host: { unmount: () => void } | undefined;

/** Gives the browser a page transition that does what `start` says, and returns how often it's asked for one. */
function browserStarts(start: ((update: Update) => unknown) | undefined) {
  const spy = start === undefined ? undefined : vi.fn(start);
  Object.defineProperty(document, "startViewTransition", { configurable: true, value: spy });
  return spy;
}

/** The part of VitePress' router that matters here: the page changes when the hook is done. */
function setup() {
  const route = reactive({ path: "/docs/inbox" });
  const router = { route } as unknown as Router;
  const Host = defineComponent({
    setup() {
      usePageTransition(router);
      return () => h("div");
    },
  });
  host = mount(Host);
  return {
    route,
    async go(to: string): Promise<void> {
      await router.onAfterPageLoad?.(to);
      route.path = new URL(to, window.location.href).pathname;
    },
  };
}

describe("usePageTransition", () => {
  beforeEach(() => {
    lessMotion = false;
    vi.useFakeTimers();
    vi.spyOn(window, "matchMedia").mockImplementation(
      () => ({ matches: lessMotion }) as MediaQueryList,
    );
  });

  afterEach(() => {
    host?.unmount();
    document.body.innerHTML = "";
    window.history.replaceState(null, "");
    Reflect.deleteProperty(document, "startViewTransition");
    vi.restoreAllMocks();
    vi.useRealTimers();
  });

  it("changes the page in a browser that can't fade", async () => {
    browserStarts(undefined);
    const { route, go } = setup();
    await go("/docs/search");
    expect(route.path).toBe("/docs/search");
  });

  it.each([
    ["for people who want less motion", () => (lessMotion = true)],
    [
      "while the search fades out by itself",
      () => {
        const dialog = document.body.appendChild(document.createElement("dialog"));
        dialog.checkVisibility = () => true;
      },
    ],
  ])("changes the page without a fade %s", async (_when, arrange) => {
    const start = browserStarts(() => ({ ready: Promise.resolve() }));
    arrange();
    const { route, go } = setup();
    await go("/docs/search");
    expect([route.path, start?.mock.calls.length]).toEqual(["/docs/search", 0]);
  });

  it.each([
    [
      "throws",
      () => {
        throw new Error("no");
      },
    ],
    ["gives nothing back", () => undefined],
    ["never starts", () => ({ ready: new Promise(() => undefined) })],
    ["gives up", () => ({ ready: Promise.reject(new Error("skipped")) })],
  ])("changes the page when the browser %s", async (_what, start) => {
    browserStarts(start);
    const { route, go } = setup();
    const gone = go("/docs/search");
    await vi.advanceTimersByTimeAsync(300);
    await gone;
    expect(route.path).toBe("/docs/search");
  });

  it("keeps the old page until the browser has its picture", async () => {
    let update: Update = () => Promise.resolve();
    browserStarts((given) => {
      update = given;
      return { ready: Promise.resolve() };
    });
    const { route, go } = setup();
    const gone = go("/docs/search");
    await flushPromises();
    const before = route.path;
    void update();
    await gone;
    expect([before, route.path]).toEqual(["/docs/inbox", "/docs/search"]);
  });

  it("tells the browser once the new page is there", async () => {
    let shown = "";
    browserStarts((update) => {
      void update().then(() => (shown = route.path));
      return { ready: Promise.resolve() };
    });
    const { route, go } = setup();
    await go("/docs/search");
    await flushPromises();
    expect(shown).toBe("/docs/search");
  });

  it.each([
    ["goes to the heading in the address", null, 1],
    ["leaves the place to Back and Forward", { scrollPosition: 900 }, 0],
  ])("%s", async (_what, state, times) => {
    const heading = document.body.appendChild(document.createElement("h2"));
    heading.id = "filters";
    heading.scrollIntoView = vi.fn();
    window.history.replaceState(state, "");
    browserStarts((update) => {
      void update();
      return { ready: Promise.resolve() };
    });
    await setup().go("/docs/search#filters");
    await flushPromises();
    expect(heading.scrollIntoView).toHaveBeenCalledTimes(times);
  });
});
