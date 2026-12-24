import { defineComponent, h, nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Inbox, PullRequestKey, Row } from "@/api/types";
import { makeTestAsk, makeTestRow } from "@/lib/testFixtures";
import { keyText } from "@/lib/keys";

const backendMock = vi.hoisted(() => ({
  getInbox: vi.fn<() => Promise<Inbox>>(),
  markSeen: vi.fn(),
  markAllSeen: vi.fn(),
  markDone: vi.fn<(key: PullRequestKey, asks: readonly string[]) => Promise<void>>(),
  undoDone: vi.fn(),
  archive: vi.fn<(keys: readonly PullRequestKey[]) => Promise<void>>(),
  unarchive: vi.fn(),
  on: vi.fn(() => () => undefined),
  getSyncStatus: vi.fn(),
  syncNow: vi.fn<() => Promise<void>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useInboxStore } from "@/stores/inbox";
import { useSyncStore } from "@/stores/sync";
import { useKeyboardShortcuts } from "./useKeyboardShortcuts";

const KEY_A: PullRequestKey = { account_id: 1, id: "PR_a" };
const KEY_B: PullRequestKey = { account_id: 1, id: "PR_b" };

function rows(): Row[] {
  return [
    makeTestRow({
      key: KEY_A,
      title: "First row",
      asks: [
        makeTestAsk({ key: "review", kind: "review_requested" }),
        makeTestAsk({ key: "reply-1", kind: "reply" }),
      ],
    }),
    makeTestRow({ key: KEY_B, title: "Second row", asks: [] }),
  ];
}

function keydown(
  target: EventTarget,
  key: string,
  init: KeyboardEventInit = {},
): KeyboardEvent {
  const event = new KeyboardEvent("keydown", {
    key,
    bubbles: true,
    cancelable: true,
    ...init,
  });
  target.dispatchEvent(event);
  return event;
}

async function setup(initialPath = "/") {
  const pinia = createPinia();
  setActivePinia(pinia);
  const inbox = useInboxStore();
  inbox.inbox = { revision: 1, rows: rows(), new_count: 0 };
  const sync = useSyncStore();
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: defineComponent({ render: () => h("div") }) },
      { path: "/plain", component: defineComponent({ render: () => h("div") }) },
    ],
  });
  await router.push(initialPath);
  await router.isReady();
  const state = { shortcutsOpened: 0, searchFocused: 0, rowClicks: [] as string[] };
  const Host = defineComponent({
    setup() {
      useKeyboardShortcuts({
        openShortcuts: () => {
          state.shortcutsOpened += 1;
        },
      });
      return () =>
        h("div", [
          h("input", {
            "data-search-input": "",
            onFocus: () => {
              state.searchFocused += 1;
            },
          }),
          ...rows().map((row) =>
            h(
              "article",
              {
                "data-row-key": keyText(row.key),
                "data-row-url": row.url,
              },
              [
                h(
                  "a",
                  {
                    "data-row-title": "",
                    href: row.url,
                    onClick: (event: Event) => {
                      event.preventDefault();
                      state.rowClicks.push(row.key.id);
                    },
                  },
                  row.title,
                ),
              ],
            ),
          ),
        ]);
    },
  });
  const wrapper = mount(Host, {
    attachTo: document.body,
    global: { plugins: [pinia, router] },
  });
  await nextTick();
  return { wrapper, router, inbox, sync, state };
}

describe("useKeyboardShortcuts", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    document.body.innerHTML = "";
    backendMock.markDone.mockResolvedValue(undefined);
    backendMock.archive.mockResolvedValue(undefined);
    backendMock.openUrl.mockResolvedValue(undefined);
    backendMock.syncNow.mockResolvedValue(undefined);
  });

  it("moves between row titles with j/k and the arrows, and opens with Enter", async () => {
    const { wrapper, state } = await setup();
    const titles = wrapper.findAll("[data-row-title]");
    expect(titles).toHaveLength(2);

    keydown(window, "j");
    expect(document.activeElement).toBe(titles[0]?.element);
    keydown(window, "ArrowDown");
    expect(document.activeElement).toBe(titles[1]?.element);
    keydown(window, "k");
    expect(document.activeElement).toBe(titles[0]?.element);
    keydown(window, "ArrowUp");
    expect(document.activeElement).toBe(titles[0]?.element);

    keydown(window, "Enter");
    expect(state.rowClicks).toEqual(["PR_a"]);
    wrapper.unmount();
  });

  it("opens GitHub with o and archives with e", async () => {
    const { wrapper } = await setup();
    keydown(window, "j");
    keydown(window, "o");
    await nextTick();
    expect(backendMock.openUrl).toHaveBeenCalledWith(
      "https://github.com/acme/web/pull/1",
    );

    keydown(window, "e");
    await nextTick();
    expect(backendMock.archive).toHaveBeenCalledWith([KEY_A]);
    wrapper.unmount();
  });

  it("marks the first conversation ask as done with d", async () => {
    const { wrapper } = await setup();
    keydown(window, "j");
    keydown(window, "d");
    await nextTick();
    expect(backendMock.markDone).toHaveBeenCalledWith(KEY_A, ["reply-1"]);
    wrapper.unmount();
  });

  it("focuses the search field with / and with the platform chord", async () => {
    const { wrapper, state } = await setup();
    keydown(window, "/");
    expect(state.searchFocused).toBe(1);
    document.body.focus();
    keydown(window, "k", { metaKey: true });
    expect(state.searchFocused).toBe(2);
    document.body.focus();
    keydown(window, "k", { ctrlKey: true });
    expect(state.searchFocused).toBe(3);
    wrapper.unmount();
  });

  it("closes the pane with Escape", async () => {
    const { wrapper, router } = await setup("/?pr=1:PR_a");
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
    keydown(window, "Escape");
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    wrapper.unmount();
  });

  it("opens the shortcuts dialog with ? and syncs with the platform chord", async () => {
    const { wrapper, state } = await setup();
    keydown(window, "?");
    expect(state.shortcutsOpened).toBe(1);

    keydown(window, "r", { metaKey: true });
    await nextTick();
    expect(backendMock.syncNow).toHaveBeenCalledOnce();
    keydown(window, "r", { ctrlKey: true });
    await nextTick();
    expect(backendMock.syncNow).toHaveBeenCalledTimes(2);
    wrapper.unmount();
  });

  it("ignores shortcuts while typing in a field or with a dialog open", async () => {
    const { wrapper, state } = await setup();
    const input = wrapper.get("input");
    const event = keydown(input.element, "j");
    expect(event.defaultPrevented).toBe(false);
    expect(document.activeElement).not.toBe(wrapper.get("[data-row-title]").element);

    const dialog = document.createElement("div");
    dialog.setAttribute("role", "dialog");
    document.body.appendChild(dialog);
    keydown(window, "j");
    expect(document.activeElement).not.toBe(wrapper.get("[data-row-title]").element);
    keydown(window, "?");
    expect(state.shortcutsOpened).toBe(0);
    dialog.remove();
    wrapper.unmount();
  });
});
