import { defineComponent, h, ref } from "vue";
import { mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Ask, PullRequestKey } from "@/api/types";
import { makeTestAsk } from "@/lib/testFixtures";
import { usePaneSeen, type PaneSeenController } from "./usePaneSeen";

const KEY: PullRequestKey = { account_id: 1, id: "PR_1" };

class FakeIntersectionObserver {
  static instances: FakeIntersectionObserver[] = [];
  readonly observed = new Set<Element>();
  readonly callback: IntersectionObserverCallback;
  readonly root: Element | null;
  readonly rootMargin: string | undefined;
  readonly thresholds: readonly number[] | undefined;

  constructor(callback: IntersectionObserverCallback, options?: IntersectionObserverInit) {
    this.callback = callback;
    this.root = (options?.root as Element | null | undefined) ?? null;
    this.rootMargin = options?.rootMargin;
    this.thresholds = options?.threshold as readonly number[] | undefined;
    FakeIntersectionObserver.instances.push(this);
  }

  observe(el: Element): void {
    this.observed.add(el);
  }

  unobserve(el: Element): void {
    this.observed.delete(el);
  }

  disconnect(): void {
    this.observed.clear();
  }

  trigger(el: Element, isIntersecting: boolean): void {
    this.callback(
      [{ target: el, isIntersecting } as IntersectionObserverEntry],
      this as unknown as IntersectionObserver,
    );
  }
}

function mountSeen(initial: readonly Ask[]) {
  const asks = ref<readonly Ask[]>(initial);
  const markSeen = vi.fn<(key: PullRequestKey, keys: readonly string[]) => Promise<unknown>>(
    () => Promise.resolve(true),
  );
  const root = ref<HTMLElement | null>(null);
  let controller: PaneSeenController | null = null;
  const Host = defineComponent({
    setup() {
      controller = usePaneSeen({
        getKey: () => KEY,
        getAsks: () => asks.value,
        markSeen,
        getRoot: () => root.value,
        delayMs: 1000,
      });
      return () => h("div", { ref: root });
    },
  });
  const wrapper = mount(Host);
  const setAskRefs = (next: readonly Ask[]): void => {
    asks.value = next;
  };
  return {
    wrapper,
    asks,
    markSeen,
    setAskRefs,
    get controller(): PaneSeenController {
      if (controller === null) throw new Error("controller not ready");
      return controller;
    },
  };
}

async function advance(ms: number): Promise<void> {
  await vi.advanceTimersByTimeAsync(ms);
}

describe("usePaneSeen", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    FakeIntersectionObserver.instances = [];
    vi.stubGlobal("IntersectionObserver", FakeIntersectionObserver);
    vi.spyOn(document, "hasFocus").mockReturnValue(true);
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it("marks a notice seen after a second and not before", async () => {
    const ask = makeTestAsk({ key: "review:0", kind: "review_requested", is_new: true });
    const harness = mountSeen([ask]);
    await advance(999);
    expect(harness.markSeen).not.toHaveBeenCalled();
    await advance(1);
    await advance(1);
    expect(harness.markSeen).toHaveBeenCalledWith(KEY, ["review:0"]);
    harness.wrapper.unmount();
  });

  it("does not mark while the window is blurred", async () => {
    const ask = makeTestAsk({ key: "review:0", kind: "review_requested", is_new: true });
    const harness = mountSeen([ask]);
    window.dispatchEvent(new Event("blur"));
    await advance(2000);
    expect(harness.markSeen).not.toHaveBeenCalled();
    window.dispatchEvent(new Event("focus"));
    await advance(1000);
    await advance(1);
    expect(harness.markSeen).toHaveBeenCalledWith(KEY, ["review:0"]);
    harness.wrapper.unmount();
  });

  it("marks a conversation only after its last comment is visible for a second", async () => {
    const ask = makeTestAsk({
      key: "reply:0",
      kind: "reply",
      is_new: true,
      thread: "t1",
      comment: "c1",
    });
    const harness = mountSeen([ask]);
    const target = document.createElement("div");
    harness.controller.setTargets(new Map([["reply:0", target]]));
    const observer = FakeIntersectionObserver.instances[0];
    if (observer === undefined) throw new Error("no observer");
    await advance(2000);
    expect(harness.markSeen).not.toHaveBeenCalled();
    observer.trigger(target, true);
    await advance(500);
    observer.trigger(target, false);
    await advance(2000);
    expect(harness.markSeen).not.toHaveBeenCalled();
    observer.trigger(target, true);
    await advance(999);
    expect(harness.markSeen).not.toHaveBeenCalled();
    await advance(1);
    await advance(1);
    expect(harness.markSeen).toHaveBeenCalledWith(KEY, ["reply:0"]);
    await advance(2000);
    expect(harness.markSeen).toHaveBeenCalledTimes(1);
    harness.wrapper.unmount();
  });

  it("marks several asks seen in one call when they come together", async () => {
    const first = makeTestAsk({ key: "review:0", kind: "review_requested", is_new: true });
    const second = makeTestAsk({ key: "ready:1", kind: "ready", is_new: true });
    const harness = mountSeen([first, second]);
    await advance(1000);
    await advance(1);
    expect(harness.markSeen).toHaveBeenCalledTimes(1);
    expect(harness.markSeen).toHaveBeenCalledWith(KEY, ["review:0", "ready:1"]);
    harness.wrapper.unmount();
  });

  it("skips asks that are already seen and ones that are not new", async () => {
    const seen = makeTestAsk({ key: "seen:0", kind: "review_requested", is_new: false });
    const harness = mountSeen([seen]);
    await advance(2000);
    expect(harness.markSeen).not.toHaveBeenCalled();
    harness.wrapper.unmount();
  });
});
