import { defineComponent, h, nextTick, ref, type Ref } from "vue";
import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { moveItem } from "@/lib/reorder";
import { useReorder } from "./useReorder";

const ROW_HEIGHT = 40;
const GAP = 4;
const LIST_HEIGHT = ROW_HEIGHT * 4 + GAP * 3;
const LISTENED = ["mousedown", "pointermove", "pointerup", "pointercancel", "keydown"] as const;

const wrappers: VueWrapper[] = [];

function rowsOf(list: Ref<HTMLElement | null>): HTMLElement[] {
  const element = list.value;
  if (element === null) return [];
  return Array.from(element.children).filter(
    (child): child is HTMLElement => child instanceof HTMLElement,
  );
}

function at(rows: readonly HTMLElement[], index: number): HTMLElement {
  const row = rows[index];
  if (row === undefined) throw new Error(`missing row ${index}`);
  return row;
}

function installLayout(list: HTMLElement | null): void {
  if (list === null) return;
  const rows = (): HTMLElement[] =>
    Array.from(list.children).filter(
      (child): child is HTMLElement => child instanceof HTMLElement,
    );
  for (const row of rows()) {
    Object.defineProperty(row, "offsetTop", {
      configurable: true,
      get: () => rows().indexOf(row) * (ROW_HEIGHT + GAP),
    });
    Object.defineProperty(row, "offsetHeight", {
      configurable: true,
      get: () => ROW_HEIGHT,
    });
    row.getBoundingClientRect = () => {
      const transform = /translateY\((-?[\d.]+)px\)/.exec(row.style.transform)?.[1];
      const shift = transform === undefined ? 0 : Number(transform);
      return new DOMRect(0, rows().indexOf(row) * (ROW_HEIGHT + GAP) + shift, 200, ROW_HEIGHT);
    };
  }
}

function pointer(type: string, init: PointerEventInit): PointerEvent {
  return new PointerEvent(type, {
    bubbles: true,
    cancelable: true,
    isPrimary: true,
    pointerId: 1,
    pointerType: "mouse",
    button: 0,
    buttons: 1,
    ...init,
  });
}

function down(target: Element, clientY = 100, init: PointerEventInit = {}): void {
  target.dispatchEvent(pointer("pointerdown", { clientY, ...init }));
}

/** What a mouse sends when its button goes down. */
function press(target: Element): MouseEvent {
  down(target);
  const event = new MouseEvent("mousedown", { bubbles: true, cancelable: true });
  target.dispatchEvent(event);
  return event;
}

function moveTo(clientY: number, init: PointerEventInit = {}): void {
  window.dispatchEvent(pointer("pointermove", { clientY, ...init }));
}

function up(clientY = 100, init: PointerEventInit = {}): void {
  window.dispatchEvent(pointer("pointerup", { clientY, ...init }));
}

function cancelPointer(init: PointerEventInit = {}): void {
  window.dispatchEvent(pointer("pointercancel", { clientY: 100, ...init }));
}

function escape(target: EventTarget = document.body): KeyboardEvent {
  const event = new KeyboardEvent("keydown", {
    key: "Escape",
    bubbles: true,
    cancelable: true,
  });
  target.dispatchEvent(event);
  return event;
}

async function setup(options: { reorder?: boolean } = {}) {
  const items = ref(["one", "two", "three", "four"]);
  const moves = vi.fn<(from: number, to: number) => void>();
  const list = ref<HTMLElement | null>(null);
  const scroller = ref<HTMLElement | null>(null);
  const showList = ref(true);
  const controller: { api: ReturnType<typeof useReorder> | null } = { api: null };
  const Host = defineComponent({
    setup() {
      const api = useReorder({
        list,
        move: (from, to) => {
          moves(from, to);
          if (options.reorder === true) items.value = moveItem(items.value, from, to);
        },
      });
      controller.api = api;
      return () =>
        h("div", { ref: scroller, class: "scroll-box" }, showList.value
          ? [
              h(
                "ul",
                { ref: list, class: "rows" },
                items.value.map((item, index) =>
                  h("li", { key: item, ...api.rowAttrs(index) }, [
                    h("button", { type: "button", "data-grip": item }, item),
                    h("button", { type: "button", class: "other" }, "Other"),
                    h("a", { href: "#", class: "link" }, "Link"),
                    h("input", { class: "field" }),
                    h("select", { class: "pick" }, [h("option", "Pick")]),
                  ]),
                ),
              ),
            ]
          : []);
    },
  });
  const wrapper = mount(Host, { attachTo: document.body });
  wrappers.push(wrapper);
  await nextTick();
  await new Promise((resolve) => setTimeout(resolve, 1));
  installLayout(list.value);
  if (controller.api === null) throw new Error("missing reorder");
  return { wrapper, api: controller.api, items, moves, list, scroller, showList };
}

function root(): HTMLElement {
  return document.documentElement;
}

function stubFrames() {
  const pending = new Map<number, FrameRequestCallback>();
  let nextId = 1;
  vi.spyOn(window, "requestAnimationFrame").mockImplementation((callback) => {
    const id = nextId;
    nextId += 1;
    pending.set(id, callback);
    return id;
  });
  vi.spyOn(window, "cancelAnimationFrame").mockImplementation((id) => {
    pending.delete(id);
  });
  return {
    run(time: number): void {
      const next = Array.from(pending.entries()).sort((a, b) => a[0] - b[0])[0];
      if (next === undefined) return;
      pending.delete(next[0]);
      next[1](time);
    },
    pending(): number {
      return pending.size;
    },
  };
}

describe("useReorder", () => {
  beforeEach(() => {
    document.body.innerHTML = "";
    root().classList.remove("is-grabbing");
  });

  afterEach(() => {
    while (wrappers.length > 0) wrappers.pop()?.unmount();
    document.body.innerHTML = "";
    root().classList.remove("is-grabbing");
    vi.restoreAllMocks();
  });

  it("changes nothing under 4 px and starts at 4 px", async () => {
    const { list, moves } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(103.9, { clientX: 900 });
    await nextTick();
    expect(root().classList.contains("is-grabbing")).toBe(false);
    expect(rows[0]?.className).toBe("sortable__row");
    expect(rows[0]?.style.transform).toBe("");
    expect(rows[1]?.className).toBe("sortable__row");
    moveTo(104, { clientX: 900 });
    await nextTick();
    expect(root().classList.contains("is-grabbing")).toBe(true);
    expect(rows[0]?.classList.contains("sortable__row--held")).toBe(true);
    expect(rows[0]?.style.transform).toBe("translateY(4px)");
    up(104);
    await flushPromises();
    expect(moves).not.toHaveBeenCalled();
  });

  it("lets the held row follow the pointer while the others make room", async () => {
    const { list } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(130);
    await nextTick();
    expect(rows[0]?.className).toBe("sortable__row sortable__row--held");
    expect(rows[0]?.style.transform).toBe("translateY(30px)");
    expect(rows[1]?.className).toBe("sortable__row sortable__row--aside");
    expect(rows[1]?.style.transform).toBe("translateY(-44px)");
    expect(rows[2]?.className).toBe("sortable__row sortable__row--aside");
    expect(rows[2]?.style.transform).toBe("");
    expect(rows[3]?.className).toBe("sortable__row sortable__row--aside");
    expect(rows[3]?.style.transform).toBe("");
  });

  it("calls move once when let go in another place", async () => {
    const { list, moves } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(190);
    up(190);
    await flushPromises();
    expect(moves).toHaveBeenCalledOnce();
    expect(moves).toHaveBeenCalledWith(0, 2);
    expect(root().classList.contains("is-grabbing")).toBe(false);
    expect(rows[0]?.className).toBe("sortable__row");
    expect(rows[0]?.style.transform).toBe("");
    expect(rows[1]?.className).toBe("sortable__row");
    expect(rows[1]?.style.transform).toBe("");
  });

  it("calls nothing when let go in the old place", async () => {
    const animate = vi
      .spyOn(HTMLElement.prototype, "animate")
      .mockReturnValue({} as Animation);
    const { list, moves } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(110);
    await nextTick();
    up(110);
    await flushPromises();
    expect(moves).not.toHaveBeenCalled();
    expect(root().classList.contains("is-grabbing")).toBe(false);
    expect(rows[0]?.style.transform).toBe("");
    expect(animate).toHaveBeenCalledOnce();
    expect(animate).toHaveBeenCalledWith(
      [
        { transform: "translateY(10px)", zIndex: 1 },
        { transform: "none", zIndex: 1 },
      ],
      { duration: 150, easing: "ease-out", composite: "add" },
    );
  });

  it("puts the row back on Escape and stops the event before the document sees it", async () => {
    const { list, moves } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(130);
    await nextTick();
    const seen = vi.fn();
    document.addEventListener("keydown", seen);
    const event = escape();
    await flushPromises();
    document.removeEventListener("keydown", seen);
    expect(event.defaultPrevented).toBe(true);
    expect(seen).not.toHaveBeenCalled();
    expect(moves).not.toHaveBeenCalled();
    expect(root().classList.contains("is-grabbing")).toBe(false);
    expect(rows[0]?.className).toBe("sortable__row");
    expect(rows[0]?.style.transform).toBe("");
    expect(rows[1]?.style.transform).toBe("");
  });

  it.each(["ArrowDown", "ArrowUp", "Tab", "a"])(
    "swallows %s while a row is held and lets go with the original place",
    async (key) => {
      const { list, moves } = await setup();
      const rows = rowsOf(list);
      down(at(rows, 0), 100);
      moveTo(130);
      await nextTick();
      const seen = vi.fn();
      document.addEventListener("keydown", seen);
      const event = new KeyboardEvent("keydown", {
        key,
        bubbles: true,
        cancelable: true,
      });
      document.body.dispatchEvent(event);
      document.removeEventListener("keydown", seen);
      expect(event.defaultPrevented).toBe(true);
      expect(seen).not.toHaveBeenCalled();
      expect(root().classList.contains("is-grabbing")).toBe(true);
      up(130);
      await flushPromises();
      expect(moves).toHaveBeenCalledOnce();
      expect(moves).toHaveBeenCalledWith(0, 1);
    },
  );

  it("lets Escape through when no row is held", async () => {
    const seen = vi.fn();
    document.addEventListener("keydown", seen);
    const event = escape();
    document.removeEventListener("keydown", seen);
    expect(event.defaultPrevented).toBe(false);
    expect(seen).toHaveBeenCalledOnce();
  });

  it("lets Escape through before the press becomes a drag", async () => {
    const { list, moves } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(102);
    const seen = vi.fn();
    document.addEventListener("keydown", seen);
    const event = escape();
    document.removeEventListener("keydown", seen);
    up(102);
    await flushPromises();
    expect(event.defaultPrevented).toBe(false);
    expect(seen).toHaveBeenCalledOnce();
    expect(moves).not.toHaveBeenCalled();
    expect(root().classList.contains("is-grabbing")).toBe(false);
  });

  it("puts the row back on pointercancel", async () => {
    const { list, moves } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(130);
    cancelPointer();
    await flushPromises();
    expect(moves).not.toHaveBeenCalled();
    expect(root().classList.contains("is-grabbing")).toBe(false);
    expect(rows[0]?.className).toBe("sortable__row");
    expect(rows[0]?.style.transform).toBe("");
  });

  it("puts the row back when a mouse move says the release was lost", async () => {
    const { list, moves } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(130);
    moveTo(200, { buttons: 0 });
    await flushPromises();
    expect(moves).not.toHaveBeenCalled();
    expect(root().classList.contains("is-grabbing")).toBe(false);
    expect(rows[0]?.className).toBe("sortable__row");
    expect(rows[0]?.style.transform).toBe("");
  });

  it("ignores another pointer while a row is held", async () => {
    const { list, moves } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(130);
    moveTo(190, { pointerId: 2 });
    await nextTick();
    expect(rows[0]?.style.transform).toBe("translateY(30px)");
    up(190, { pointerId: 2 });
    await flushPromises();
    expect(moves).not.toHaveBeenCalled();
    expect(root().classList.contains("is-grabbing")).toBe(true);
    up(130, { pointerId: 1 });
    await flushPromises();
    expect(moves).toHaveBeenCalledWith(0, 1);
  });

  it.each([
    ["the second mouse button", { button: 1, buttons: 4 }],
    ["Ctrl+click", { ctrlKey: true }],
    ["a pointer that is not primary", { isPrimary: false }],
  ])("ignores a press with %s", async (_name, init) => {
    const { list, moves } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100, init);
    moveTo(130);
    up(130);
    await flushPromises();
    expect(root().classList.contains("is-grabbing")).toBe(false);
    expect(rows[0]?.className).toBe("sortable__row");
    expect(moves).not.toHaveBeenCalled();
  });

  it.each([
    ["a button", ".other"],
    ["a link", ".link"],
    ["an input", ".field"],
    ["a select", ".pick"],
  ])("does not drag a mouse from %s in the row", async (_name, selector) => {
    const { list } = await setup();
    const rows = rowsOf(list);
    const target = rows[0]?.querySelector(selector);
    if (target === undefined || target === null) throw new Error("missing control");
    down(target, 100);
    moveTo(130);
    await nextTick();
    expect(root().classList.contains("is-grabbing")).toBe(false);
    expect(rows[0]?.className).toBe("sortable__row");
    expect(rows[0]?.style.transform).toBe("");
  });

  it("drags a mouse from the handle", async () => {
    const { list, moves } = await setup();
    const rows = rowsOf(list);
    const handle = rows[0]?.querySelector("[data-grip]");
    if (handle === undefined || handle === null) throw new Error("missing handle");
    down(handle, 100);
    moveTo(130);
    await nextTick();
    expect(rows[0]?.classList.contains("sortable__row--held")).toBe(true);
    up(130);
    await flushPromises();
    expect(moves).toHaveBeenCalledWith(0, 1);
  });

  it.each(["touch", "pen"])("does not drag a %s from the row", async (pointerType) => {
    const { list } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100, { pointerType });
    moveTo(130, { pointerType });
    await nextTick();
    expect(root().classList.contains("is-grabbing")).toBe(false);
    expect(rows[0]?.className).toBe("sortable__row");
  });

  it.each(["touch", "pen"])("drags a %s from the handle", async (pointerType) => {
    const { list, moves } = await setup();
    const rows = rowsOf(list);
    const handle = rows[0]?.querySelector("[data-grip]");
    if (handle === undefined || handle === null) throw new Error("missing handle");
    down(handle, 100, { pointerType });
    moveTo(130, { pointerType });
    await nextTick();
    expect(rows[0]?.classList.contains("sortable__row--held")).toBe(true);
    up(130, { pointerType });
    await flushPromises();
    expect(moves).toHaveBeenCalledWith(0, 1);
  });

  it("scrolls near the bottom edge and stops where the list ends", async () => {
    const { list, scroller } = await setup();
    const box = scroller.value;
    const listEl = list.value;
    if (box === null || listEl === null) throw new Error("missing list");
    box.style.overflowY = "scroll";
    Object.defineProperty(box, "clientHeight", { configurable: true, value: 100 });
    Object.defineProperty(box, "scrollHeight", { configurable: true, value: 500 });
    box.scrollTop = 0;
    box.getBoundingClientRect = () => new DOMRect(0, 100, 200, 100);
    listEl.getBoundingClientRect = () =>
      new DOMRect(0, 100 - box.scrollTop, 200, LIST_HEIGHT);
    const frames = stubFrames();
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(200);
    await nextTick();
    expect(frames.pending()).toBe(1);
    frames.run(1000);
    expect(box.scrollTop).toBe(0);
    frames.run(1016);
    await nextTick();
    expect(box.scrollTop).toBeCloseTo(9.6, 5);
    expect(rows[0]?.style.transform).toBe("translateY(109.6px)");
    for (let time = 1032; time < 1400; time += 16) frames.run(time);
    expect(box.scrollTop).toBeCloseTo(LIST_HEIGHT - 100, 5);
    frames.run(1400);
    expect(box.scrollTop).toBeCloseTo(LIST_HEIGHT - 100, 5);
  });

  it("scrolls near the top edge", async () => {
    const { list, scroller } = await setup();
    const box = scroller.value;
    const listEl = list.value;
    if (box === null || listEl === null) throw new Error("missing list");
    box.style.overflowY = "scroll";
    Object.defineProperty(box, "clientHeight", { configurable: true, value: 100 });
    Object.defineProperty(box, "scrollHeight", { configurable: true, value: 500 });
    box.scrollTop = 100;
    box.getBoundingClientRect = () => new DOMRect(0, 100, 200, 100);
    listEl.getBoundingClientRect = () =>
      new DOMRect(0, 100 - box.scrollTop, 200, LIST_HEIGHT);
    const frames = stubFrames();
    const rows = rowsOf(list);
    down(at(rows, 1), 104);
    moveTo(100);
    frames.run(1000);
    frames.run(1016);
    await nextTick();
    expect(box.scrollTop).toBeCloseTo(100 - 9.6, 5);
    expect(Number(/translateY\((-?[\d.]+)px\)/.exec(rows[1]?.style.transform ?? "")?.[1])).toBeCloseTo(
      -13.6,
      5,
    );
  });

  it("selects no text from a press on the row", async () => {
    const { list } = await setup();
    expect(press(at(rowsOf(list), 0)).defaultPrevented).toBe(true);
  });

  it("takes the focus from a handle when a mouse presses another row", async () => {
    const { list } = await setup();
    const rows = rowsOf(list);
    const handle = rows[0]?.querySelector<HTMLElement>("[data-grip]");
    handle?.focus();
    expect(document.activeElement).toBe(handle);
    press(at(rows, 1));
    expect(document.activeElement).toBe(document.body);
  });

  it.each([
    ["the handle", "[data-grip]"],
    ["another button", ".other"],
    ["an input", ".field"],
  ])("lets a press give the focus to %s", async (_name, selector) => {
    const { list } = await setup();
    const target = rowsOf(list)[0]?.querySelector(selector);
    if (target === undefined || target === null) throw new Error("missing control");
    expect(press(target).defaultPrevented).toBe(false);
  });

  it("cleans up listeners and the grabbing class when the component goes away", async () => {
    const { wrapper, list } = await setup();
    const add = vi.spyOn(window, "addEventListener");
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(130);
    await nextTick();
    expect(root().classList.contains("is-grabbing")).toBe(true);
    const added = add.mock.calls.filter((call) =>
      LISTENED.includes(call[0] as (typeof LISTENED)[number]),
    );
    const signals: AbortSignal[] = [];
    for (const call of added) {
      const options = call[2];
      if (typeof options !== "object" || options === null) {
        throw new Error("missing listener options");
      }
      const signal = "signal" in options ? options.signal : undefined;
      if (!(signal instanceof AbortSignal)) throw new Error("missing listener signal");
      signals.push(signal);
    }
    expect(signals).toHaveLength(LISTENED.length);
    for (const signal of signals) expect(signal.aborted).toBe(false);
    wrapper.unmount();
    expect(root().classList.contains("is-grabbing")).toBe(false);
    for (const signal of signals) expect(signal.aborted).toBe(true);
    const event = escape();
    expect(event.defaultPrevented).toBe(false);
  });

  it("ends the drag when the list goes away", async () => {
    const { list, moves, showList } = await setup();
    const rows = rowsOf(list);
    down(at(rows, 0), 100);
    moveTo(130);
    await nextTick();
    showList.value = false;
    await flushPromises();
    expect(root().classList.contains("is-grabbing")).toBe(false);
    expect(moves).not.toHaveBeenCalled();
  });

  it("glides every row at least a pixel from where it was", async () => {
    const animate = vi
      .spyOn(HTMLElement.prototype, "animate")
      .mockReturnValue({} as Animation);
    const { api, items, list } = await setup();
    await api.glide(() => {
      items.value = moveItem(items.value, 0, 1);
    });
    const rows = rowsOf(list);
    expect(rows.map((row) => row.textContent?.includes("one"))).toEqual([
      false,
      true,
      false,
      false,
    ]);
    expect(items.value[0]).toBe("two");
    expect(animate).toHaveBeenCalledTimes(2);
    expect(animate).toHaveBeenCalledWith(
      [{ transform: "translateY(44px)" }, { transform: "none" }],
      { duration: 150, easing: "ease-out", composite: "add" },
    );
    expect(animate).toHaveBeenCalledWith(
      [{ transform: "translateY(-44px)" }, { transform: "none" }],
      { duration: 150, easing: "ease-out", composite: "add" },
    );
  });

  it("keeps the moved row above the others on its way", async () => {
    const animate = vi
      .spyOn(HTMLElement.prototype, "animate")
      .mockReturnValue({} as Animation);
    const { api, items } = await setup();
    await api.glide(() => {
      items.value = moveItem(items.value, 0, 1);
    }, 0);
    expect(animate).toHaveBeenCalledTimes(2);
    expect(animate).toHaveBeenCalledWith(
      [{ transform: "translateY(44px)" }, { transform: "none" }],
      { duration: 150, easing: "ease-out", composite: "add" },
    );
    expect(animate).toHaveBeenCalledWith(
      [
        { transform: "translateY(-44px)", zIndex: 1 },
        { transform: "none", zIndex: 1 },
      ],
      { duration: 150, easing: "ease-out", composite: "add" },
    );
  });

  it("skips rows less than a pixel away", async () => {
    const animate = vi
      .spyOn(HTMLElement.prototype, "animate")
      .mockReturnValue({} as Animation);
    const { api, list } = await setup();
    const rows = rowsOf(list);
    let after = false;
    const beforeTops = [0, 44, 88, 132];
    const afterTops = [0.9, 43, 87.9, 133];
    rows.forEach((row, index) => {
      row.getBoundingClientRect = () =>
        new DOMRect(0, after ? (afterTops[index] ?? 0) : (beforeTops[index] ?? 0), 200, 40);
    });
    await api.glide(() => {
      after = true;
    });
    expect(animate).toHaveBeenCalledTimes(2);
    expect(animate).toHaveBeenCalledWith(
      [{ transform: "translateY(1px)" }, { transform: "none" }],
      { duration: 150, easing: "ease-out", composite: "add" },
    );
    expect(animate).toHaveBeenCalledWith(
      [{ transform: "translateY(-1px)" }, { transform: "none" }],
      { duration: 150, easing: "ease-out", composite: "add" },
    );
  });

  it("does not glide with reduced motion", async () => {
    vi.spyOn(window, "matchMedia").mockReturnValue({ matches: true } as MediaQueryList);
    const animate = vi
      .spyOn(HTMLElement.prototype, "animate")
      .mockReturnValue({} as Animation);
    const { api, items } = await setup();
    await api.glide(() => {
      items.value = moveItem(items.value, 0, 1);
    });
    expect(items.value[0]).toBe("two");
    expect(animate).not.toHaveBeenCalled();
  });
});
