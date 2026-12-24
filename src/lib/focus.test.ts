import { afterEach, describe, expect, it } from "vitest";

import { activePageLink } from "./focus";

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
