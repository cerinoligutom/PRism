import { defineComponent, h, nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, PullRequestKey, Row, Settings } from "@/api/types";
import { makeTestRow } from "@/lib/testFixtures";
import { SECTION_ORDER } from "@/lib/sections";

const backendMock = vi.hoisted(() => ({
  getArchive: vi.fn<() => Promise<Row[]>>(),
  on: vi.fn(),
  unarchive: vi.fn<(keys: readonly PullRequestKey[]) => Promise<void>>(),
  archive: vi.fn<(keys: readonly PullRequestKey[]) => Promise<void>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useAccountsStore } from "@/stores/accounts";
import { useAppearanceStore } from "@/stores/appearance";
import { useArchiveStore } from "@/stores/archive";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";
import ArchiveView from "./ArchiveView.vue";

const NOW = Math.floor(Date.now() / 1000);
const DAY = 86_400;

const ACCOUNT_1: Account = {
  id: 1,
  login: "ada",
  label: "Personal",
  avatar_url: null,
  scopes: [],
};
const ACCOUNT_2: Account = {
  id: 2,
  login: "ben",
  label: "Work",
  avatar_url: null,
  scopes: [],
};

const settingsValue: Settings = {
  sections: SECTION_ORDER.map((section) => ({ section, visible: true })),
  recent_days: 30,
  signals: {
    conversations: true,
    reviews: true,
    team_reviews: false,
    changes_requested: true,
    problems: true,
    ready: true,
  },
  notifications: true,
  views: [],
  archive_after_days: 30,
  sync_seconds: 60,
  check_for_updates: false,
  tray_icon: true,
  tray_menu: { layout: "folded", full_rows: false, row_end: "place", limit: 15 },
  told_it_keeps_running: false,
  last_seen_version: null,
};

const PaneStub = defineComponent({
  name: "PullRequestPane",
  props: { pullRequest: Object, ask: String, row: Object },
  render() {
    const row = this.$props.row as Row | null;
    return h("aside", { class: "detail" }, [
      h("span", { class: "pane-title" }, row?.title ?? "no row"),
      h("div", { "data-pane-scroll": "", tabindex: "0" }),
    ]);
  },
});

function row(
  accountId: number,
  id: string,
  title: string,
  archivedDaysAgo: number,
  state: "merged" | "closed" = "merged",
): Row {
  return makeTestRow({
    key: { account_id: accountId, id },
    title,
    owner: "acme",
    repo: "web",
    number: archivedDaysAgo,
    url: `https://github.com/acme/web/pull/${archivedDaysAgo}`,
    state,
    status: state,
    archived_at: NOW - archivedDaysAgo * DAY,
    updated_at: NOW - archivedDaysAgo * DAY,
    lists: {
      authored: true,
      review_requested: false,
      assigned: false,
      involved: true,
      tracked: false,
    },
  });
}

function defaultRows(): Row[] {
  return [row(1, "old", "Old merged work", 4), row(1, "new", "Fresh closed work", 1, "closed")];
}

function settle(ms = 0): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

async function setup(options: {
  rows?: Row[];
  path?: string;
  accounts?: Account[];
  selectedId?: number | null;
} = {}) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const accounts = useAccountsStore();
  accounts.accounts = options.accounts ?? [ACCOUNT_1];
  accounts.selectedId = options.selectedId ?? null;
  useInboxStore().inbox = { revision: 1, rows: [], new_count: 0 };
  useSettingsStore().settings = {
    ...settingsValue,
    sections: settingsValue.sections.map((section) => ({ ...section })),
  };
  useSettingsStore().loaded = true;
  useAppearanceStore().density = "comfortable";
  backendMock.getArchive.mockResolvedValue(options.rows ?? defaultRows());
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/archive", name: "archive", component: ArchiveView },
      { path: "/list/:name", name: "list", component: defineComponent({ render: () => h("div") }) },
    ],
  });
  await router.push(options.path ?? "/archive");
  await router.isReady();
  const wrapper = mount(ArchiveView, {
    attachTo: document.body,
    global: {
      plugins: [pinia, router],
      stubs: { PullRequestPane: PaneStub },
    },
  });
  await settle();
  await nextTick();
  return { wrapper, router, accounts, archive: useArchiveStore() };
}

describe("ArchiveView", () => {
  let listener: (() => void) | null = null;

  beforeEach(() => {
    vi.clearAllMocks();
    document.body.innerHTML = "";
    window.localStorage.clear();
    listener = null;
    backendMock.on.mockImplementation((_event: string, callback: () => void) => {
      listener = callback;
      return () => {
        listener = null;
      };
    });
    backendMock.unarchive.mockResolvedValue(undefined);
    backendMock.archive.mockResolvedValue(undefined);
    backendMock.openUrl.mockResolvedValue(undefined);
  });

  afterEach(() => {
    document.body.innerHTML = "";
  });

  it("loads the archive when opened, newest first, without asks or waits or list controls", async () => {
    const { wrapper } = await setup();
    expect(backendMock.getArchive).toHaveBeenCalledTimes(1);
    expect(wrapper.get(".page-head__title").text()).toBe("Archive");
    expect(wrapper.find(".page-head__summary").exists()).toBe(false);
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Fresh closed work",
      "Old merged work",
    ]);
    expect(wrapper.find(".row__asks").exists()).toBe(false);
    expect(wrapper.get(".row__meta__opened").text()).toContain("archived 1d ago");
    expect(wrapper.find('select[aria-label="Sort pull requests"]').exists()).toBe(false);
    expect(wrapper.text()).not.toContain("Save as view");
    expect(wrapper.find(".filter-chips").exists()).toBe(false);
    wrapper.unmount();
    expect(listener).toBeNull();
  });

  it("reloads on inbox-changed without losing the scroll position", async () => {
    const { wrapper } = await setup();
    const scroll = wrapper.get(".list__scroll");
    (scroll.element as HTMLElement).scrollTop = 42;
    backendMock.getArchive.mockResolvedValue([
      row(1, "old", "Old merged work", 4),
      row(1, "new", "Fresh closed work", 1, "closed"),
      row(1, "third", "Another archived row", 2, "merged"),
    ]);
    listener?.();
    await settle();
    await nextTick();
    expect(backendMock.getArchive).toHaveBeenCalledTimes(2);
    expect(wrapper.findAll("[data-row-title]")).toHaveLength(3);
    expect(wrapper.get(".list__scroll").element).toBe(scroll.element);
    expect((scroll.element as HTMLElement).scrollTop).toBe(42);
    wrapper.unmount();
  });

  it("starts at the top after a search", async () => {
    const { wrapper, router } = await setup();
    wrapper.get(".list__scroll").element.scrollTop = 42;
    await router.push("/archive?q=merged");
    await settle();
    expect(wrapper.get(".list__scroll").element.scrollTop).toBe(0);
    wrapper.unmount();
  });

  it("filters by the account selected in the sidebar", async () => {
    const { wrapper, accounts } = await setup({
      accounts: [ACCOUNT_1, ACCOUNT_2],
      rows: [
        row(1, "one", "Mine merged", 2),
        row(2, "two", "Theirs merged", 1),
      ],
    });
    expect(wrapper.findAll("[data-row-title]")).toHaveLength(2);
    accounts.select(1);
    await nextTick();
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Mine merged",
    ]);
    accounts.select(2);
    await nextTick();
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Theirs merged",
    ]);
    wrapper.unmount();
  });

  it("searches through the route query and restores everything when cleared", async () => {
    const { wrapper, router } = await setup();
    const input = wrapper.get("[data-search-input]");
    await input.setValue("fresh");
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.q).toBe("fresh");
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Fresh closed work",
    ]);

    await input.setValue("nothing at all");
    await settle();
    await nextTick();
    expect(wrapper.text()).toContain("Nothing matches");
    const clear = wrapper.findAll("button").find((button) => button.text() === "Clear the search");
    await clear?.trigger("click");
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.q).toBe("");
    expect(wrapper.findAll("[data-row-title]")).toHaveLength(2);
    wrapper.unmount();

    const fromQuery = await setup({ path: "/archive?q=old" });
    expect(fromQuery.wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Old merged work",
    ]);
    fromQuery.wrapper.unmount();
  });

  it("shows the archive empty state with the configured retention or when off", async () => {
    const empty = await setup({ rows: [] });
    expect(empty.wrapper.get(".empty__title").text()).toBe("The archive is empty");
    expect(empty.wrapper.get(".empty__text").text()).toBe(
      "Pull requests that were merged or closed move here after 30 days without an update.",
    );
    expect(empty.wrapper.find(".page-head__summary").exists()).toBe(false);
    empty.wrapper.unmount();

    const off = await setup({ rows: [] });
    useSettingsStore().settings = {
      ...useSettingsStore().settings,
      archive_after_days: 0,
    };
    await nextTick();
    expect(off.wrapper.get(".empty__text").text()).toBe(
      "Pull requests you archive show up here.",
    );
    off.wrapper.unmount();
  });

  it("opens the pane and shows the title at once from the archive rows", async () => {
    const { wrapper, router } = await setup();
    await wrapper.get("[data-row-title]").trigger("click");
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.pr).toBe("1:new");
    expect(wrapper.get(".pane-title").text()).toBe("Fresh closed work");
    wrapper.unmount();
  });

  it("has a head and its buttons open the archived pull requests", async () => {
    const { wrapper } = await setup();
    expect(wrapper.findAll("[data-row-group]")).toHaveLength(1);
    expect(wrapper.get(".group-head__title").text()).toBe("Pull requests");
    expect(wrapper.get(".group-head__count").text()).toBe("2");
    expect(wrapper.find(".group-head__toggle").exists()).toBe(false);
    expect(wrapper.get('[data-open-all="github"]').attributes("aria-label")).toBe(
      "Open all 2 on GitHub",
    );

    await wrapper.get('[data-open-all="github"]').trigger("click");
    await settle();
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual([
      "https://github.com/acme/web/pull/1",
      "https://github.com/acme/web/pull/4",
    ]);

    backendMock.openUrl.mockClear();
    await wrapper.get('[data-open-all="unravel"]').trigger("click");
    await settle();
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual([
      "https://www.unravel.sh/acme/web/pull/1",
      "https://www.unravel.sh/acme/web/pull/4",
    ]);
    wrapper.unmount();
  });
});
