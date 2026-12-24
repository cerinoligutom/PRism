import { describe, expect, it, vi } from "vitest";

import { focusTitle, pageRowElements, titleForRow } from "./rowElements";

describe("row element helpers", () => {
  it("finds the title in a row or on the row itself", () => {
    document.body.innerHTML = `
      <article data-row-key="1:a"><a data-row-title href="#">A</a></article>
      <button data-row-key="1:b" data-row-title>B</button>
    `;
    const article = document.body.querySelector("article");
    const button = document.body.querySelector("button");
    if (article === null || button === null) throw new Error("missing rows");
    expect(titleForRow(article)?.textContent).toBe("A");
    expect(titleForRow(button)).toBe(button);
  });

  it("lists page rows without the pane's copy of the open row", () => {
    document.body.innerHTML = `
      <main class="list">
        <article data-row-key="1:a"><a data-row-title href="#">A</a></article>
        <article data-row-key="1:b"><a data-row-title href="#">B</a></article>
      </main>
      <aside class="detail" data-row-key="1:a"><span data-row-title>Pane</span></aside>
    `;
    expect(pageRowElements().map((row) => row.dataset.rowKey)).toEqual(["1:a", "1:b"]);
    const list = document.querySelector("main");
    if (list === null) throw new Error("missing list");
    expect(pageRowElements(list)).toHaveLength(2);
  });

  it("focuses a title and scrolls it into view", () => {
    document.body.innerHTML = `<button data-row-key="1:a" data-row-title>A</button>`;
    const title = document.body.querySelector("button");
    if (title === null) throw new Error("missing title");
    const scroll = vi.fn();
    Object.defineProperty(title, "scrollIntoView", { value: scroll });
    focusTitle(title);
    expect(document.activeElement).toBe(title);
    expect(scroll).toHaveBeenCalledWith({ block: "nearest" });
  });
});
