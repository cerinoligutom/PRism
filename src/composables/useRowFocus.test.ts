import { defineComponent, h, nextTick, ref } from "vue";
import { mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";

import { useRowFocus } from "./useRowFocus";

interface RowItem {
  key: string;
  group: number;
}

const wrappers: VueWrapper[] = [];

async function settle(): Promise<void> {
  await nextTick();
  await new Promise((resolve) => setTimeout(resolve, 0));
}

async function setup(initial: RowItem[]) {
  const rows = ref<RowItem[]>(initial);
  const Host = defineComponent({
    setup() {
      const container = ref<HTMLElement | null>(null);
      useRowFocus(container);
      return () =>
        h("main", { ref: container }, [
          h("input", { "data-search-input": "" }),
          ...[1, 2].map((group) =>
            h(
              "section",
              { key: group, "data-group": group },
              rows.value
                .filter((row) => row.group === group)
                .map((row) =>
                  h(
                    "button",
                    {
                      key: row.key,
                      type: "button",
                      "data-row-key": row.key,
                      "data-row-title": "",
                      "data-row-url": `https://github.com/acme/web/pull/${row.key}`,
                    },
                    row.key,
                  ),
                ),
            ),
          ),
        ]);
    },
  });
  const wrapper = mount(Host, { attachTo: document.body });
  wrappers.push(wrapper);
  await nextTick();
  return { rows, wrapper };
}

function title(key: string): HTMLElement {
  const element = document.querySelector<HTMLElement>(
    `[data-row-key="${key}"] [data-row-title], [data-row-key="${key}"][data-row-title]`,
  );
  if (element === null) throw new Error(`missing row ${key}`);
  return element;
}

describe("useRowFocus", () => {
  afterEach(() => {
    while (wrappers.length > 0) wrappers.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("follows the same pull request when it moves to another section", async () => {
    const { rows } = await setup([
      { key: "a", group: 1 },
      { key: "b", group: 1 },
      { key: "c", group: 2 },
    ]);
    title("b").focus();
    rows.value = [
      { key: "a", group: 1 },
      { key: "b", group: 2 },
      { key: "c", group: 2 },
    ];
    await settle();
    expect(document.activeElement).toBe(title("b"));
    expect(document.activeElement?.closest("[data-group]")?.getAttribute("data-group")).toBe("2");
  });

  it("focuses the row in the same position when the focused row is removed", async () => {
    const { rows } = await setup([
      { key: "a", group: 1 },
      { key: "b", group: 1 },
      { key: "c", group: 1 },
    ]);
    title("b").focus();
    rows.value = [
      { key: "a", group: 1 },
      { key: "c", group: 1 },
    ];
    await settle();
    expect(document.activeElement).toBe(title("c"));
  });

  it("focuses the last row when the focused last row is removed", async () => {
    const { rows } = await setup([
      { key: "a", group: 1 },
      { key: "b", group: 1 },
      { key: "c", group: 1 },
    ]);
    title("c").focus();
    rows.value = [
      { key: "a", group: 1 },
      { key: "b", group: 1 },
    ];
    await settle();
    expect(document.activeElement).toBe(title("b"));
  });

  it("does nothing while the focus is in the search field", async () => {
    const { rows } = await setup([
      { key: "a", group: 1 },
      { key: "b", group: 1 },
    ]);
    const input = document.querySelector<HTMLInputElement>("[data-search-input]");
    if (input === null) throw new Error("missing search");
    input.focus();
    rows.value = [{ key: "b", group: 1 }];
    await settle();
    expect(document.activeElement).toBe(input);
  });

  it("keeps focus on the row when an unrelated row changes", async () => {
    const { rows } = await setup([
      { key: "a", group: 1 },
      { key: "b", group: 1 },
    ]);
    title("b").focus();
    rows.value = [
      { key: "new", group: 1 },
      { key: "a", group: 1 },
      { key: "b", group: 1 },
    ];
    await settle();
    expect(document.activeElement).toBe(title("b"));
  });
});
