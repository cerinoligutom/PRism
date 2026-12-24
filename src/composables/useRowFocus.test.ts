import { defineComponent, h, nextTick, ref } from "vue";
import { mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";

import { useRowFocus } from "./useRowFocus";

interface RowItem {
  key: string;
  group: number;
  ask?: string;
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
                      key: `${row.key} ${row.ask ?? ""}`,
                      type: "button",
                      "data-row-key": row.key,
                      "data-row-ask": row.ask,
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

const RowWithActions = defineComponent({
  props: { itemKey: { type: String, required: true } },
  setup(props) {
    const focused = ref(false);
    function onFocusOut(event: FocusEvent): void {
      const current = event.currentTarget;
      const next = event.relatedTarget;
      if (current instanceof HTMLElement && next instanceof Node && current.contains(next)) {
        return;
      }
      focused.value = false;
    }
    return () =>
      h(
        "article",
        {
          "data-row-key": props.itemKey,
          "data-row-url": `https://github.com/acme/web/pull/${props.itemKey}`,
          onFocusin: () => {
            focused.value = true;
          },
          onFocusout: onFocusOut,
        },
        [
          h(
            "a",
            {
              "data-row-title": "",
              href: "#",
              onClick: (event: Event) => event.preventDefault(),
            },
            props.itemKey,
          ),
          h("button", { type: "button", class: "row-line" }, "line"),
          focused.value
            ? h("button", { type: "button", class: "row-action" }, "Archive")
            : null,
        ],
      );
  },
});

async function setupWithHidingActions(keys: readonly string[]) {
  const Host = defineComponent({
    setup() {
      const container = ref<HTMLElement | null>(null);
      useRowFocus(container);
      return () =>
        h(
          "main",
          { ref: container },
          keys.map((key) => h(RowWithActions, { key, itemKey: key })),
        );
    },
  });
  const wrapper = mount(Host, { attachTo: document.body });
  wrappers.push(wrapper);
  await nextTick();
  return { wrapper };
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

  it("doesn't jump to another line of the same pull request when a line is removed", async () => {
    const { rows, wrapper } = await setup([
      { key: "482", ask: "reply", group: 1 },
      { key: "472", ask: "comment", group: 1 },
      { key: "482", ask: "mention", group: 2 },
      { key: "1192", ask: "blocked", group: 2 },
    ]);
    wrapper.get<HTMLElement>('[data-row-ask="mention"]').element.focus();

    rows.value = rows.value.filter((row) => row.ask !== "mention");
    await settle();

    expect((document.activeElement as HTMLElement).dataset.rowAsk).toBe("blocked");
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

  it("does not pull focus back when a row hides its buttons as focus leaves it", async () => {
    await setupWithHidingActions(["a", "b"]);
    title("a").focus();
    await nextTick();
    const action = document.querySelector<HTMLElement>(
      '[data-row-key="a"] .row-action',
    );
    if (action === null) throw new Error("missing row actions");
    action.focus();
    expect(document.activeElement).toBe(action);

    const row = document.querySelector<HTMLElement>('[data-row-key="a"]');
    if (row === null) throw new Error("missing row a");
    // Browsers check microtasks between listeners, so the row hides its
    // buttons before the document hears the bubbling focusout. Happy DOM runs
    // every listener before microtasks, so this event stays out of the bubble.
    row.dispatchEvent(
      new FocusEvent("focusout", { bubbles: false, relatedTarget: title("b") }),
    );
    await settle();
    expect(row.querySelector(".row-action")).toBeNull();
    expect(document.activeElement?.closest('[data-row-key="a"]')).toBeNull();
  });
});
