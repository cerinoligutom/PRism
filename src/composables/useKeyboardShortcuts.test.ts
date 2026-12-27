import { defineComponent, h, nextTick, ref, type Ref } from "vue";
import { mount, type VueWrapper } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter, useRoute, type Router } from "vue-router";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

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
  unarchive: vi.fn<(keys: readonly PullRequestKey[]) => Promise<void>>(),
  getArchive: vi.fn<() => Promise<Row[]>>(),
  on: vi.fn(() => () => undefined),
  getSyncStatus: vi.fn(),
  syncNow: vi.fn<() => Promise<void>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useRowFocus } from "@/composables/useRowFocus";
import OpenAll from "@/components/shell/OpenAll.vue";
import { useArchiveStore } from "@/stores/archive";
import { useInboxStore } from "@/stores/inbox";
import { useSyncStore } from "@/stores/sync";
import { useToastStore } from "@/stores/toast";
import { useKeyboardShortcuts } from "./useKeyboardShortcuts";

const KEY_A: PullRequestKey = { account_id: 1, id: "PR_a" };
const KEY_B: PullRequestKey = { account_id: 1, id: "PR_b" };
const KEY_C: PullRequestKey = { account_id: 1, id: "PR_c" };

function row(key: PullRequestKey, number: number, title: string, repo = "web"): Row {
  return makeTestRow({
    key,
    title,
    owner: "acme",
    repo,
    number,
    url: `https://github.com/acme/${repo}/pull/${number}`,
    asks: [makeTestAsk({ key: `done-${number}`, kind: "reply" })],
  });
}

function rowWithTwoConversations(): Row {
  return {
    ...row(KEY_A, 1, "First row"),
    asks: [
      makeTestAsk({ key: "first", kind: "reply" }),
      makeTestAsk({ key: "second", kind: "mention" }),
    ],
  };
}

function defaultRows(): Row[] {
  return [
    row(KEY_A, 1, "First row"),
    row(KEY_B, 2, "Second row"),
    row(KEY_C, 3, "Third row"),
  ];
}

function keydown(target: EventTarget, key: string, init: KeyboardEventInit = {}): KeyboardEvent {
  const event = new KeyboardEvent("keydown", {
    key,
    bubbles: true,
    cancelable: true,
    ...init,
  });
  target.dispatchEvent(event);
  return event;
}

function settle(ms = 30): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

interface Harness {
  wrapper: VueWrapper;
  router: Router;
  rows: Ref<Row[]>;
  state: { shortcutsOpened: number; searchFocused: number };
}

const mounted: VueWrapper[] = [];

async function setup(
  initialPath = "/",
  initialRows: Row[] = defaultRows(),
  options: { covered?: boolean } = {},
): Promise<Harness> {
  const pinia = createPinia();
  setActivePinia(pinia);
  const inbox = useInboxStore();
  inbox.inbox = { revision: 1, rows: initialRows, new_count: 0 };
  const archive = useArchiveStore();
  archive.rows = initialPath.startsWith("/archive")
    ? initialRows.map((item) => ({ ...item, archived_at: 1_000 }))
    : [];
  const sync = useSyncStore();
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", name: "inbox", component: defineComponent({ render: () => h("div") }) },
      { path: "/archive", name: "archive", component: defineComponent({ render: () => h("div") }) },
      { path: "/settings", redirect: "/settings/inbox" },
      {
        path: "/settings/inbox",
        name: "settings",
        component: defineComponent({ render: () => h("div") }),
      },
    ],
  });
  await router.push(initialPath);
  await router.isReady();
  const rows = ref<Row[]>(initialRows);
  const state = { shortcutsOpened: 0, searchFocused: 0 };
  const Host = defineComponent({
    setup() {
      const route = useRoute();
      const container = ref<HTMLElement | null>(null);
      useRowFocus(container);
      useKeyboardShortcuts({
        openShortcuts: () => {
          state.shortcutsOpened += 1;
        },
      });
      return () => {
        const groups = new Map<string, Row[]>();
        for (const item of rows.value) {
          const label = `${item.owner}/${item.repo}`;
          const bucket = groups.get(label);
          if (bucket === undefined) groups.set(label, [item]);
          else bucket.push(item);
        }
        return h("div", [
          h(
            "div",
            {
              ref: container,
              style:
                options.covered === true && route.query.pr
                  ? { visibility: "hidden" }
                  : undefined,
            },
            [
              h("input", {
                "data-search-input": "",
                onFocus: () => {
                  state.searchFocused += 1;
                },
              }),
              ...Array.from(groups.entries()).map(([label, items]) =>
                h(
                  "section",
                  {
                    key: label,
                    "data-row-group": "",
                  },
                  [
                    h(OpenAll, { rows: items }),
                    ...items.map((item) =>
                      h(
                        "article",
                        {
                          key: keyText(item.key),
                          "data-row-key": keyText(item.key),
                          "data-row-url": item.url,
                        },
                        [
                          h(
                            "a",
                            {
                              "data-row-title": "",
                              href: item.url,
                              onClick: (event: Event) => event.preventDefault(),
                            },
                            item.title,
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
          route.query.pr
            ? (() => {
                const active = rows.value.find(
                  (item) => keyText(item.key) === route.query.pr,
                );
                return h(
                  "aside",
                  {
                    class: "detail",
                    "data-row-key": route.query.pr,
                    "data-row-url": active?.url ?? null,
                  },
                  [h("div", { "data-pane-scroll": "", tabindex: "0" }, "pane")],
                );
              })()
            : null,
        ]);
      };
    },
  });
  const wrapper = mount(Host, {
    attachTo: document.body,
    global: { plugins: [pinia, router] },
  });
  mounted.push(wrapper);
  await nextTick();
  void sync;
  return { wrapper, router, rows, state };
}

async function titleOf(key: PullRequestKey): Promise<HTMLElement> {
  const element = document.querySelector<HTMLElement>(
    `[data-row-key="${keyText(key)}"] [data-row-title]`,
  );
  if (element === null) throw new Error("missing row title");
  return element;
}

describe("useKeyboardShortcuts", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    document.body.innerHTML = "";
    document.title = "PRism";
    backendMock.markDone.mockResolvedValue(undefined);
    backendMock.archive.mockResolvedValue(undefined);
    backendMock.unarchive.mockResolvedValue(undefined);
    backendMock.syncNow.mockResolvedValue(undefined);
    backendMock.openUrl.mockResolvedValue(undefined);
  });

  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("moves through rows with j/k and the arrow keys", async () => {
    await setup();
    keydown(window, "j");
    expect(document.activeElement).toBe(await titleOf(KEY_A));
    keydown(window, "ArrowDown");
    expect(document.activeElement).toBe(await titleOf(KEY_B));
    keydown(window, "k");
    expect(document.activeElement).toBe(await titleOf(KEY_A));
    keydown(window, "ArrowUp");
    expect(document.activeElement).toBe(await titleOf(KEY_A));
    keydown(window, "k");
    expect(document.activeElement).toBe(await titleOf(KEY_A));
  });

  it("starts j at the open row when nothing has focus", async () => {
    const { router } = await setup("/?pr=1:PR_b");
    expect(router.currentRoute.value.query.pr).toBe("1:PR_b");
    keydown(window, "j");
    expect(document.activeElement).toBe(await titleOf(KEY_C));
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_c");
  });

  it("starts j at the top when nothing has focus", async () => {
    await setup("/");
    keydown(window, "j");
    expect(document.activeElement).toBe(await titleOf(KEY_A));
  });

  it("shows the next pull request while the pane is open, replacing history", async () => {
    const { router } = await setup();
    keydown(window, "j");
    keydown(window, "Enter");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
    expect(document.activeElement?.hasAttribute("data-pane-scroll")).toBe(true);

    keydown(window, "j");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_b");
    expect(document.activeElement).toBe(await titleOf(KEY_B));

    router.back();
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("leaves arrow keys to scroll inside the pane", async () => {
    const { router } = await setup();
    keydown(window, "j");
    keydown(window, "Enter");
    await settle();
    const pane = document.querySelector<HTMLElement>("[data-pane-scroll]");
    if (pane === null) throw new Error("missing pane");
    pane.focus();
    const event = keydown(pane, "ArrowDown");
    expect(event.defaultPrevented).toBe(false);
    expect(document.activeElement).toBe(pane);
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
  });

  it("takes no keys on a page without rows", async () => {
    await setup("/", []);
    const down = keydown(window, "ArrowDown");
    const up = keydown(window, "ArrowUp");
    const j = keydown(window, "j");
    expect(down.defaultPrevented).toBe(false);
    expect(up.defaultPrevented).toBe(false);
    expect(j.defaultPrevented).toBe(false);
  });

  it("leaves rows inside an inert sample alone", async () => {
    const { router } = await setup("/", []);
    const sample = document.createElement("div");
    sample.setAttribute("inert", "");
    sample.innerHTML = `
      <section data-row-group>
        <article data-row-key="1:PR_sample" data-row-url="https://github.com/acme/web/pull/482">
          <a data-row-title href="https://github.com/acme/web/pull/482">Sample</a>
          <button data-open-all>Open all</button>
        </article>
      </section>
    `;
    document.body.appendChild(sample);
    keydown(window, "j");
    keydown(window, "k");
    keydown(window, "Enter");
    keydown(window, "o");
    const openAll = keydown(window, "O", { shiftKey: true });
    await settle();
    expect(document.activeElement).not.toBe(sample.querySelector("[data-row-title]"));
    expect(backendMock.openUrl).not.toHaveBeenCalled();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    expect(openAll.defaultPrevented).toBe(false);
  });

  it("opens the pane with Enter and returns focus to the row with Escape", async () => {
    const { router } = await setup();
    keydown(window, "j");
    keydown(window, "Enter");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
    expect(document.activeElement?.hasAttribute("data-pane-scroll")).toBe(true);

    keydown(window, "Escape");
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    expect(document.activeElement).toBe(await titleOf(KEY_A));
  });

  it("keeps the pane open and focuses search with / and Cmd/Ctrl+K in the split layout", async () => {
    const { router, state } = await setup("/?pr=1:PR_b");
    const input = document.querySelector<HTMLElement>("[data-search-input]");
    if (input === null) throw new Error("missing search");

    const slash = keydown(window, "/");
    expect(slash.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(input);
    expect(router.currentRoute.value.query.pr).toBe("1:PR_b");
    expect(state.searchFocused).toBe(1);

    input.blur();
    const chord = keydown(window, "k", { metaKey: true });
    expect(chord.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(input);
    expect(router.currentRoute.value.query.pr).toBe("1:PR_b");
    expect(state.searchFocused).toBe(2);
  });

  it("closes the pane before focusing a search field it covers", async () => {
    const { router, state } = await setup("/?pr=1:PR_b", defaultRows(), {
      covered: true,
    });
    const input = document.querySelector<HTMLElement>("[data-search-input]");
    if (input === null) throw new Error("missing search");
    const realFocus = input.focus.bind(input);
    vi.spyOn(input, "focus").mockImplementation(() => {
      if (router.currentRoute.value.query.pr !== undefined) return;
      realFocus();
    });

    const slash = keydown(window, "/");
    expect(slash.defaultPrevented).toBe(true);
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    expect(document.activeElement).toBe(input);
    expect(state.searchFocused).toBe(1);

    await router.push("/?pr=1:PR_b");
    await settle();
    input.blur();
    const chord = keydown(window, "k", { ctrlKey: true });
    expect(chord.defaultPrevented).toBe(true);
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    expect(document.activeElement).toBe(input);
    expect(state.searchFocused).toBe(2);
  });

  it("moves through pull requests with j and k while the list is covered", async () => {
    const { router } = await setup("/?pr=1:PR_a", defaultRows(), {
      covered: true,
    });
    keydown(window, "j");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_b");
    keydown(window, "j");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_c");
    keydown(window, "j");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_c");
    keydown(window, "k");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_b");
    keydown(window, "k");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
  });

  it("closes a covered pane with Escape and restores focus to the row", async () => {
    const { router } = await setup("/", defaultRows(), { covered: true });
    const first = await titleOf(KEY_A);
    first.focus();
    keydown(window, "Enter");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
    expect(document.activeElement?.hasAttribute("data-pane-scroll")).toBe(true);

    keydown(window, "Escape");
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    expect(document.activeElement).toBe(first);
  });

  it("opens GitHub from a row and from the pane", async () => {
    const { router } = await setup();
    keydown(window, "j");
    keydown(window, "o");
    expect(backendMock.openUrl).toHaveBeenLastCalledWith("https://github.com/acme/web/pull/1");

    keydown(window, "Enter");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
    backendMock.openUrl.mockClear();
    keydown(window, "o");
    expect(backendMock.openUrl).toHaveBeenCalledWith("https://github.com/acme/web/pull/1");
  });

  it("leaves u and Shift+U alone on a focused row, in a group and with an opened pull request", async () => {
    const { router } = await setup("/", [
      row(KEY_A, 1, "First row", "web"),
      row(KEY_B, 2, "Second row", "web"),
    ]);
    const title = await titleOf(KEY_A);
    title.focus();
    expect(title.closest("[data-row-group]")).not.toBeNull();
    for (const [key, init] of [
      ["u", {}],
      ["U", { shiftKey: true }],
    ] as const) {
      const event = keydown(window, key, init);
      await settle();
      expect(event.defaultPrevented).toBe(false);
      expect(backendMock.openUrl).not.toHaveBeenCalled();

      keydown(window, "Enter");
      await settle();
      expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
      const inPane = keydown(window, key, init);
      await settle();
      expect(inPane.defaultPrevented).toBe(false);
      expect(backendMock.openUrl).not.toHaveBeenCalled();
      keydown(window, "Escape");
      await settle();
    }
  });

  it("opens every pull request in the focused row's group on GitHub", async () => {
    await setup("/", [
      row(KEY_A, 1, "First row", "web"),
      row(KEY_B, 2, "Second row", "web"),
      row(KEY_C, 3, "Third row", "api"),
    ]);
    (await titleOf(KEY_B)).focus();
    keydown(window, "O", { shiftKey: true });
    await settle();
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual([
      "https://github.com/acme/web/pull/1",
      "https://github.com/acme/web/pull/2",
    ]);
  });

  it("opens the group of the row open in the pane", async () => {
    await setup("/?pr=1:PR_c", [
      row(KEY_A, 1, "First row", "web"),
      row(KEY_B, 2, "Second row", "web"),
      row(KEY_C, 3, "Third row", "api"),
    ]);
    const pane = document.querySelector<HTMLElement>("[data-pane-scroll]");
    if (pane === null) throw new Error("missing pane");
    pane.focus();
    keydown(window, "O", { shiftKey: true });
    await settle();
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual([
      "https://github.com/acme/api/pull/3",
    ]);
  });

  it("decides by shiftKey, so caps lock with Shift opens the group and O without Shift opens one", async () => {
    await setup("/", [row(KEY_A, 1, "First row"), row(KEY_B, 2, "Second row")]);
    (await titleOf(KEY_A)).focus();
    keydown(window, "o", { shiftKey: true });
    await settle();
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual([
      "https://github.com/acme/web/pull/1",
      "https://github.com/acme/web/pull/2",
    ]);

    backendMock.openUrl.mockClear();
    const single = keydown(window, "O");
    await settle();
    expect(single.defaultPrevented).toBe(true);
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual([
      "https://github.com/acme/web/pull/1",
    ]);
  });

  it("does nothing with Shift+O where there is no group", async () => {
    await setup("/", [row(KEY_A, 1, "First row"), row(KEY_B, 2, "Second row")]);
    for (const group of document.querySelectorAll("[data-row-group]")) {
      group.removeAttribute("data-row-group");
    }
    (await titleOf(KEY_A)).focus();
    const github = keydown(window, "O", { shiftKey: true });
    await settle();
    expect(github.defaultPrevented).toBe(false);
    expect(backendMock.openUrl).not.toHaveBeenCalled();
  });

  it("opens the group once while Shift+O is held", async () => {
    await setup("/", [row(KEY_A, 1, "First row"), row(KEY_B, 2, "Second row")]);
    (await titleOf(KEY_A)).focus();
    keydown(window, "O", { shiftKey: true });
    for (let count = 0; count < 5; count += 1) {
      keydown(window, "O", { shiftKey: true, repeat: true });
      await settle();
    }
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual([
      "https://github.com/acme/web/pull/1",
      "https://github.com/acme/web/pull/2",
    ]);
  });

  it("marks the first conversation done with d from the row or pane", async () => {
    const { router } = await setup();
    keydown(window, "j");
    keydown(window, "d");
    await nextTick();
    expect(backendMock.markDone).toHaveBeenCalledWith(KEY_A, ["done-1"]);

    keydown(window, "Enter");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
    keydown(window, "d");
    await nextTick();
    expect(backendMock.markDone).toHaveBeenCalledTimes(2);
  });

  it("marks the conversation of the focused line done with d", async () => {
    await setup("/", [rowWithTwoConversations()]);
    const title = await titleOf(KEY_A);
    title.closest("article")?.setAttribute("data-row-ask", "second");
    title.focus();
    keydown(window, "d");
    await nextTick();
    expect(backendMock.markDone).toHaveBeenCalledWith(KEY_A, ["second"]);
  });

  it("marks the conversation done at which the pull request was opened", async () => {
    await setup("/?pr=1:PR_a&ask=second", [rowWithTwoConversations()]);
    keydown(window, "d");
    await nextTick();
    expect(backendMock.markDone).toHaveBeenCalledWith(KEY_A, ["second"]);
  });

  it.each([
    ["second", [["second"]]],
    ["checks", []],
  ])("only marks the focused card %s when it is a conversation", async (ask, marked) => {
    await setup("/?pr=1:PR_a", [rowWithTwoConversations()]);
    const card = document.createElement("button");
    card.dataset.askKey = ask;
    document.querySelector("[data-pane-scroll]")?.append(card);
    card.focus();
    keydown(window, "d");
    await nextTick();
    expect(backendMock.markDone.mock.calls.map((call) => call[1])).toEqual(marked);
  });

  it.each([
    ["goes on to the next row when it leaves its section", "needs_reply", KEY_B],
    ["stays on a row that also needs a review", "needs_review", KEY_A],
  ] as const)("%s after its last conversation is done", async (_name, section, focused) => {
    await setup("/", defaultRows().map((item) => ({ ...item, section })));
    keydown(window, "j");
    keydown(window, "d");
    await settle();
    expect(document.activeElement).toBe(await titleOf(focused));
  });

  it("puts the focus back on the row when marking its conversation fails", async () => {
    backendMock.markDone.mockRejectedValueOnce(new Error("no"));
    await setup("/", defaultRows().map((item) => ({ ...item, section: "needs_reply" })));
    keydown(window, "j");
    keydown(window, "d");
    await settle();
    expect(document.activeElement).toBe(await titleOf(KEY_A));
  });

  it("archives three rows with three e presses and moves focus along", async () => {
    const { rows, wrapper } = await setup();
    const inbox = useInboxStore();
    backendMock.archive.mockImplementation(async (keys) => {
      const key = keys[0];
      if (key === undefined) return;
      rows.value = rows.value.filter((item) => item.key.id !== key.id);
      inbox.inbox = {
        ...inbox.inbox,
        rows: inbox.rows.filter((item) => item.key.id !== key.id),
      };
      await nextTick();
    });
    keydown(window, "j");
    keydown(window, "e");
    await settle(60);
    expect(document.activeElement).toBe(await titleOf(KEY_B));
    keydown(window, "e");
    await settle(60);
    expect(document.activeElement).toBe(await titleOf(KEY_C));
    keydown(window, "e");
    await settle(60);
    expect(backendMock.archive.mock.calls.map((call) => call[0]?.[0]?.id)).toEqual([
      "PR_a",
      "PR_b",
      "PR_c",
    ]);
    expect(wrapper.exists()).toBe(true);
  });

  it.each([
    ["o", () => backendMock.openUrl],
    ["d", () => backendMock.markDone],
    ["e", () => backendMock.archive],
  ])("acts on one pull request while %s is held down", async (key, action) => {
    await setup();
    keydown(window, "j");
    keydown(window, key);
    for (let count = 0; count < 5; count += 1) {
      keydown(window, key, { repeat: true });
      await settle();
    }
    expect(action()).toHaveBeenCalledTimes(1);
  });

  it("syncs once while Cmd/Ctrl+R is held down, and never reloads the page", async () => {
    await setup();
    keydown(window, "r", { metaKey: true });
    const held = keydown(window, "r", { metaKey: true, repeat: true });
    expect(held.defaultPrevented).toBe(true);
    expect(backendMock.syncNow).toHaveBeenCalledTimes(1);
  });

  it("undoes the newest toast with an action with Cmd/Ctrl+Z", async () => {
    await setup();
    const toast = useToastStore();
    const older = vi.fn();
    const newer = vi.fn();
    toast.show("Older", { duration: 0, action: { label: "Undo", run: older } });
    toast.show("Plain", { duration: 0 });
    toast.show("Newer", { duration: 0, action: { label: "Undo", run: newer } });

    const first = keydown(window, "z", { metaKey: true });
    expect(first.defaultPrevented).toBe(true);
    expect(newer).toHaveBeenCalledOnce();
    expect(older).not.toHaveBeenCalled();
    expect(toast.toasts.some((item) => item.message === "Newer")).toBe(false);

    const second = keydown(window, "z", { ctrlKey: true });
    expect(second.defaultPrevented).toBe(true);
    expect(older).toHaveBeenCalledOnce();
    expect(toast.toasts.some((item) => item.message === "Older")).toBe(false);

    const none = keydown(window, "z", { metaKey: true });
    expect(none.defaultPrevented).toBe(false);
  });

  it("does nothing without a toast that has an action", async () => {
    await setup();
    const toast = useToastStore();
    toast.show("Plain", { duration: 0 });
    const event = keydown(window, "z", { metaKey: true });
    expect(event.defaultPrevented).toBe(false);
    expect(toast.toasts).toHaveLength(1);
  });

  it("leaves undo in a text field to the field", async () => {
    await setup();
    const toast = useToastStore();
    const run = vi.fn();
    toast.show("With action", { duration: 0, action: { label: "Undo", run } });
    const input = document.querySelector<HTMLElement>("[data-search-input]");
    if (input === null) throw new Error("missing search");
    input.focus();
    const event = keydown(input, "z", { metaKey: true });
    expect(event.defaultPrevented).toBe(false);
    expect(run).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(input);
    expect(toast.toasts).toHaveLength(1);
  });

  it("moves focus to the next row when d removes the current row", async () => {
    const { rows } = await setup();
    backendMock.markDone.mockImplementation(async () => {
      rows.value = rows.value.filter((item) => item.key.id !== "PR_a");
      await nextTick();
    });
    keydown(window, "j");
    keydown(window, "d");
    await settle(120);
    expect(document.activeElement).toBe(await titleOf(KEY_B));
  });

  it("archives the open row with e from the pane and shows the row that takes its place", async () => {
    const { router } = await setup();
    keydown(window, "j");
    keydown(window, "Enter");
    await settle();
    keydown(window, "e");
    await settle();
    expect(backendMock.archive).toHaveBeenCalledWith([KEY_A]);
    expect(router.currentRoute.value.query.pr).toBe("1:PR_b");
  });

  it("takes out of the archive with e on the archive page", async () => {
    const { router } = await setup("/archive");
    keydown(window, "j");
    keydown(window, "e");
    await settle(60);
    expect(backendMock.unarchive).toHaveBeenCalledWith([KEY_A]);
    expect(backendMock.archive).not.toHaveBeenCalled();
    expect(router.currentRoute.value.path).toBe("/archive");
  });

  it("focuses the search field with / and with the platform chord", async () => {
    const { state } = await setup();
    keydown(window, "/");
    expect(state.searchFocused).toBe(1);
    (document.activeElement as HTMLElement | null)?.blur();
    keydown(window, "k", { metaKey: true });
    expect(state.searchFocused).toBe(2);
    (document.activeElement as HTMLElement | null)?.blur();
    keydown(window, "k", { ctrlKey: true });
    expect(state.searchFocused).toBe(3);
  });

  it("opens settings with Cmd/Ctrl+, even while typing, but not in a dialog", async () => {
    const { router } = await setup();
    const input = document.querySelector<HTMLElement>("[data-search-input]");
    if (input === null) throw new Error("missing search");
    input.focus();
    const chord = keydown(input, ",", { metaKey: true });
    expect(chord.defaultPrevented).toBe(true);
    await settle();
    expect(router.currentRoute.value.path).toBe("/settings/inbox");

    await router.push("/?pr=1:PR_b");
    await settle();
    keydown(window, ",", { ctrlKey: true });
    await settle();
    expect(router.currentRoute.value.path).toBe("/settings/inbox");

    await router.push("/");
    await settle();
    const dialog = document.createElement("div");
    dialog.setAttribute("role", "dialog");
    document.body.appendChild(dialog);
    keydown(window, ",", { metaKey: true });
    await settle();
    expect(router.currentRoute.value.path).toBe("/");
  });

  it("opens the shortcuts dialog with ?", async () => {
    const { state } = await setup();
    keydown(window, "?");
    expect(state.shortcutsOpened).toBe(1);
  });

  it("syncs with Cmd/Ctrl+R and F5 everywhere, even while typing or in a dialog", async () => {
    await setup();
    const input = document.querySelector<HTMLElement>("[data-search-input]");
    if (input === null) throw new Error("missing search");
    const chord = keydown(input, "r", { metaKey: true });
    expect(chord.defaultPrevented).toBe(true);
    expect(backendMock.syncNow).toHaveBeenCalledTimes(1);

    const ctrl = keydown(window, "r", { ctrlKey: true });
    expect(ctrl.defaultPrevented).toBe(true);
    expect(backendMock.syncNow).toHaveBeenCalledTimes(2);

    const f5 = keydown(window, "F5");
    expect(f5.defaultPrevented).toBe(true);
    expect(backendMock.syncNow).toHaveBeenCalledTimes(3);

    const dialog = document.createElement("div");
    dialog.setAttribute("role", "dialog");
    document.body.appendChild(dialog);
    const inDialog = keydown(dialog, "r", { metaKey: true });
    expect(inDialog.defaultPrevented).toBe(true);
    expect(backendMock.syncNow).toHaveBeenCalledTimes(4);
  });

  it("ignores bare shortcuts while typing in a field or with a dialog open", async () => {
    const { state } = await setup();
    const input = document.querySelector<HTMLElement>("[data-search-input]");
    if (input === null) throw new Error("missing search");
    input.focus();
    const inInput = keydown(input, "j");
    expect(inInput.defaultPrevented).toBe(false);
    expect(document.activeElement).toBe(input);

    const dialog = document.createElement("div");
    dialog.setAttribute("role", "dialog");
    document.body.appendChild(dialog);
    keydown(window, "?");
    expect(state.shortcutsOpened).toBe(0);
  });
});
