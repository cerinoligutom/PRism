import { defineComponent, h, nextTick, ref } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { PullRequestKey, Row } from "@/api/types";
import { makeTestRow } from "@/lib/testFixtures";
import { backendMock } from "@/testing/backendMock";

vi.mock("@/api", async () => {
  const { backendMock } = await import("@/testing/backendMock");
  return { backend: backendMock };
});

import { useArchiveStore } from "@/stores/archive";
import { useInboxStore } from "@/stores/inbox";
import { useToastStore } from "@/stores/toast";
import { useRowActions } from "./useRowActions";

const KEY_A: PullRequestKey = { account_id: 1, id: "PR_a" };
const KEY_B: PullRequestKey = { account_id: 1, id: "PR_b" };
const KEY_C: PullRequestKey = { account_id: 1, id: "PR_c" };

function row(key: PullRequestKey, number: number): Row {
  return makeTestRow({
    key,
    number,
    url: `https://github.com/acme/web/pull/${number}`,
  });
}

const mounted: Array<{ unmount: () => void }> = [];

async function setup(options: {
  path?: string;
  inboxRows?: Row[];
  archiveRows?: Row[];
  /** What the page lists, when it isn't one row for each pull request. */
  listed?: readonly { key: PullRequestKey; ask?: string }[];
} = {}) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const inbox = useInboxStore();
  inbox.inbox = {
    revision: 1,
    rows: options.inboxRows ?? [row(KEY_A, 1), row(KEY_B, 2), row(KEY_C, 3)],
    new_count: 0,
  };
  const archive = useArchiveStore();
  archive.rows = options.archiveRows ?? [];
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: "/", component: defineComponent({ render: () => h("div") }) }],
  });
  await router.push(options.path ?? "/?pr=1:PR_a");
  await router.isReady();
  const holder: { actions: ReturnType<typeof useRowActions> | null } = { actions: null };
  const rows = ref(options.listed ?? [{ key: KEY_A }, { key: KEY_B }, { key: KEY_C }]);
  const Host = defineComponent({
    setup() {
      const actions = useRowActions();
      holder.actions = actions;
      return () => h("div", { class: "list-scroll" }, [
        ...rows.value.map(({ key, ask }) =>
          h("div", {
            "data-row-key": `${key.account_id}:${key.id}`,
            "data-row-url": "https://github.com/acme/web/pull/1",
            ...(ask === undefined ? {} : { "data-row-ask": ask }),
          }),
        ),
      ]);
    },
  });
  const wrapper = mount(Host, {
    attachTo: document.body,
    global: { plugins: [pinia, router] },
  });
  mounted.push(wrapper);
  await nextTick();
  return { wrapper, router, inbox, archive, actions: holder.actions! };
}

describe("useRowActions", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.resetHandler();
    backendMock.archive.mockResolvedValue(undefined);
    backendMock.unarchive.mockResolvedValue(undefined);
    backendMock.openUrl.mockResolvedValue(undefined);
    document.body.innerHTML = "";
  });

  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("archives an inbox row and shows the next row in the pane at its ask", async () => {
    const { actions, router } = await setup({
      listed: [{ key: KEY_A }, { key: KEY_B, ask: "ask-b" }, { key: KEY_C }],
    });
    await expect(actions.archiveRow(KEY_A)).resolves.toBe(true);
    expect(backendMock.archive).toHaveBeenCalledWith([KEY_A]);
    expect(router.currentRoute.value.query.pr).toBe("1:PR_b");
    expect(router.currentRoute.value.query.ask).toBe("ask-b");
  });

  it.each([
    ["the opened one has the focus", ".detail button", "[data-pane-scroll]"],
    ["nothing has it, as after a click in WebKit", "", "[data-pane-scroll]"],
    ["something else on the page has it", ".elsewhere", ".elsewhere"],
  ])("moves the focus along after archiving when %s", async (_name, before, after) => {
    const { actions } = await setup();
    document.body.insertAdjacentHTML(
      "beforeend",
      '<button class="elsewhere"></button><aside class="detail"><button></button><div data-pane-scroll tabindex="0"></div></aside>',
    );
    if (before !== "") document.querySelector<HTMLElement>(before)?.focus();
    await actions.archiveRow(KEY_A);
    expect(document.activeElement).toBe(document.querySelector(after));
  });

  it("takes an archived row out and shows the next row in the pane", async () => {
    const archived = [row(KEY_A, 1), row(KEY_B, 2), row(KEY_C, 3)].map((item) => ({
      ...item,
      archived_at: 1_000,
    }));
    const { actions, router, archive } = await setup({
      archiveRows: archived,
      inboxRows: [],
    });
    await expect(actions.archiveRow(KEY_A)).resolves.toBe(true);
    expect(backendMock.unarchive).toHaveBeenCalledWith([KEY_A]);
    expect(backendMock.archive).not.toHaveBeenCalled();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_b");
    expect(archive.rows.map((item) => item.key.id)).toEqual(["PR_b", "PR_c"]);
  });

  it("goes from the open line to the next pull request when one has several lines", async () => {
    const { actions, router } = await setup({
      path: "/?pr=1:PR_a&ask=a2",
      listed: [
        { key: KEY_A, ask: "a1" },
        { key: KEY_B, ask: "b1" },
        { key: KEY_A, ask: "a2" },
        { key: KEY_A, ask: "a3" },
        { key: KEY_C, ask: "c1" },
      ],
    });
    await expect(actions.archiveRow(KEY_A)).resolves.toBe(true);
    expect(router.currentRoute.value.query.pr).toBe("1:PR_c");
    expect(router.currentRoute.value.query.ask).toBe("c1");
  });

  it("closes the pane when the open row is last in the list", async () => {
    const { actions, router } = await setup({ path: "/?pr=1:PR_c" });
    await expect(actions.archiveRow(KEY_C)).resolves.toBe(true);
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("leaves everything as it was when archiving fails", async () => {
    backendMock.archive.mockRejectedValueOnce(new Error("no"));
    const { actions, router, inbox } = await setup();
    await expect(actions.archiveRow(KEY_A)).resolves.toBe(false);
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
    expect(inbox.rows.map((item) => item.key.id)).toEqual(["PR_a", "PR_b", "PR_c"]);
    expect(useToastStore().toasts[0]?.variant).toBe("danger");
  });

  it("restores the archive and keeps the pane when taking out fails", async () => {
    const archived = [row(KEY_A, 1), row(KEY_B, 2)].map((item) => ({
      ...item,
      archived_at: 1_000,
    }));
    backendMock.unarchive.mockRejectedValueOnce(new Error("no"));
    const { actions, router, archive } = await setup({
      archiveRows: archived,
      inboxRows: [],
    });
    await expect(actions.archiveRow(KEY_A)).resolves.toBe(false);
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
    expect(archive.rows.map((item) => item.key.id)).toEqual(["PR_a", "PR_b"]);
  });

  it("does nothing when the pull request is in neither list", async () => {
    const { actions } = await setup({ inboxRows: [], archiveRows: [] });
    await expect(actions.archiveRow(KEY_A)).resolves.toBe(false);
    expect(backendMock.archive).not.toHaveBeenCalled();
    expect(backendMock.unarchive).not.toHaveBeenCalled();
  });

  it("opens the next row's ask from an activity row", async () => {
    const { actions, router } = await setup({
      path: "/?pr=1:PR_a&ask=ask-a",
      inboxRows: [row(KEY_A, 1)],
    });
    actions.openAsk(KEY_B, "ask-b");
    await new Promise((resolve) => setTimeout(resolve, 0));
    await nextTick();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_b");
    expect(router.currentRoute.value.query.ask).toBe("ask-b");
  });
});
