import { afterEach, describe, expect, it, vi } from "vitest";

import { activePageLink, moveFocus } from "./focus";

describe("activePageLink", () => {
  afterEach(() => {
    document.body.innerHTML = "";
  });

  it("finds the element the router marks as the current page", () => {
    const link = document.createElement("a");
    link.href = "/list/authored";
    link.setAttribute("aria-current", "page");
    document.body.appendChild(link);
    expect(activePageLink()).toBe(link);
  });

  it("returns null when nothing is current", () => {
    document.body.innerHTML = '<a href="/">Inbox</a>';
    expect(activePageLink()).toBeNull();
  });
});

describe("moveFocus", () => {
  afterEach(() => {
    document.body.innerHTML = "";
  });

  function link(): HTMLAnchorElement {
    const element = document.createElement("a");
    element.href = "/";
    document.body.appendChild(element);
    return element;
  }

  const click = (): boolean => document.body.dispatchEvent(new Event("pointerdown", { bubbles: true }));
  const press = (key: string, more: KeyboardEventInit = {}): boolean =>
    document.body.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, ...more }));

  it.each([
    ["a key", () => [click(), press("j")], { preventScroll: true, focusVisible: true }],
    ["a key with Shift", () => [click(), press("O", { shiftKey: true })], { preventScroll: true, focusVisible: true }],
    ["a click", () => [press("j"), click()], { preventScroll: true }],
    ["a shortcut after a click", () => [click(), press("z", { ctrlKey: true })], { preventScroll: true }],
  ])("shows the ring as the last input asks for: %s", (_name, act, expected) => {
    const target = link();
    const focus = vi.spyOn(target, "focus");
    act();
    moveFocus(target, { preventScroll: true });
    expect(focus).toHaveBeenCalledExactlyOnceWith(expected);
  });

  it("counts a key that the page handles itself", () => {
    const target = link();
    const focus = vi.spyOn(target, "focus");
    const stop = (event: Event): void => event.stopPropagation();
    click();
    document.body.addEventListener("keydown", stop);
    press("ArrowDown");
    document.body.removeEventListener("keydown", stop);
    moveFocus(target);
    expect(focus).toHaveBeenCalledExactlyOnceWith({ focusVisible: true });
  });

  it("does nothing without an element", () => {
    const before = link();
    before.focus();
    moveFocus(null);
    expect(document.activeElement).toBe(before);
  });
});
