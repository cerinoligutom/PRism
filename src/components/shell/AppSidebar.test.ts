import { defineComponent, h, nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, Inbox, Row, Settings, SyncStatus } from "@/api/types";
import PRismLogo from "@/components/ui/PRismLogo.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import { makeTestRow } from "@/lib/testFixtures";

const backendMock = vi.hoisted(() => ({
  syncNow: vi.fn<() => Promise<void>>(),
  getSyncStatus: vi.fn(),
  on: vi.fn(() => () => undefined),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useAccountsStore } from "@/stores/accounts";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";
import { useSyncStore } from "@/stores/sync";
import { tooltipOf } from "@/testing/tooltips";
import AppSidebar from "./AppSidebar.vue";

const Empty = defineComponent({ render: () => h("div") });

function settings(views: Settings["views"]): Settings {
  return {
    sections: [],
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
    views,
    archive_after_days: 30,
    sync_seconds: 60,
    check_for_updates: false,
    tray_icon: true,
    tray_menu: { layout: "folded", full_rows: false, row_end: "place", limit: 15 },
    told_it_keeps_running: false,
    last_seen_version: null,
  };
}

const ACCOUNTS: Account[] = [
  { id: 1, login: "ada", label: "Personal", avatar_url: null, scopes: [] },
  { id: 2, login: "ben-okafor", label: "Work", avatar_url: null, scopes: [] },
];

function sampleRows(): Row[] {
  return [
    makeTestRow({
      key: { account_id: 1, id: "a" },
      title: "Needs review",
      is_new: true,
      lists: {
        authored: true,
        review_requested: false,
        assigned: false,
        involved: true,
        tracked: false,
      },
      checks: { state: "failed", total: 2, passed: 1, failed: 1, running: 0 },
    }),
    makeTestRow({
      key: { account_id: 1, id: "b" },
      title: "Review requested",
      is_new: false,
      lists: {
        authored: false,
        review_requested: true,
        assigned: false,
        involved: true,
        tracked: false,
      },
    }),
    makeTestRow({
      key: { account_id: 1, id: "c" },
      title: "Merged",
      state: "merged",
      status: "merged",
      is_new: false,
      lists: {
        authored: true,
        review_requested: false,
        assigned: false,
        involved: true,
        tracked: false,
      },
    }),
  ];
}

async function setup(
  options: {
    accounts?: Account[];
    rows?: Row[];
    views?: Settings["views"];
    statuses?: SyncStatus[];
  } = {},
) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const accounts = useAccountsStore();
  accounts.accounts = options.accounts ?? ACCOUNTS;
  const inbox = useInboxStore();
  const inboxValue: Inbox = {
    revision: 1,
    rows: options.rows ?? sampleRows(),
    new_count: 1,
  };
  inbox.inbox = inboxValue;
  inbox.loaded = true;
  const settingsStore = useSettingsStore();
  settingsStore.settings = settings(
    options.views ?? [
      {
        id: "v1",
        name: "Failing",
        list: "all",
        query: "is:failing",
        group: "none",
        sort: "updated",
      },
    ],
  );
  useSyncStore().statuses = options.statuses ?? [];
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: Empty },
      { path: "/activity", component: Empty },
      { path: "/stats", component: Empty },
      { path: "/archive", component: Empty },
      { path: "/guide", component: Empty },
      { path: "/settings/:panel?", component: Empty },
      { path: "/list/:name", component: Empty },
      { path: "/view/:id", component: Empty },
    ],
  });
  await router.push("/");
  await router.isReady();
  const wrapper = mount(AppSidebar, { global: { plugins: [pinia, router] } });
  return { wrapper, accounts, router };
}

describe("AppSidebar", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  it("shows the inbox, lists and saved views with counts", async () => {
    const { wrapper } = await setup();
    const inboxLink = wrapper.get('a[href="/"]');
    expect(inboxLink.text()).toContain("Inbox");
    expect(inboxLink.get(".sidebar__new").text()).toBe("1");
    expect(tooltipOf(inboxLink, ".sidebar__new")).toMatchObject({ text: "1 pull request has something new" });
    expect(inboxLink.classes()).toContain("sidebar__link--active");

    const authored = wrapper.get('a[href="/list/authored"]');
    expect(authored.text()).toContain("Authored by me");
    expect(authored.text()).toContain("1");
    const review = wrapper.get('a[href="/list/review_requested"]');
    expect(review.text()).toContain("Review requests");
    expect(review.text()).toContain("1");

    const view = wrapper.get('a[href="/view/v1"]');
    expect(view.text()).toContain("Failing");
    expect(view.text()).toContain("1");
  });

  it("has links to Activity, Archive, Guide and Settings", async () => {
    const { wrapper } = await setup();
    expect(wrapper.find('a[href="/activity"]').exists()).toBe(true);
    const stats = wrapper.get('a[href="/stats"]');
    expect(stats.text()).toContain("Stats");
    expect(stats.find("svg.icon").exists()).toBe(true);
    expect(
      wrapper.get('a[href="/activity"]').element.compareDocumentPosition(stats.element) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).not.toBe(0);
    expect(wrapper.find('a[href="/archive"]').exists()).toBe(true);
    expect(wrapper.find('a[href="/guide"]').exists()).toBe(true);
    expect(wrapper.find('a[href="/settings"]').exists()).toBe(true);
  });

  it("puts Guide in the foot between Archive and Settings", async () => {
    const { wrapper } = await setup();
    const footLinks = wrapper.findAll(".sidebar__foot a").map((link) => link.attributes("href"));
    expect(footLinks.indexOf("/guide")).toBe(footLinks.indexOf("/archive") + 1);
    expect(footLinks.indexOf("/guide")).toBe(footLinks.indexOf("/settings") - 1);
    expect(wrapper.get('a[href="/guide"]').text()).toBe("Guide");
    expect(wrapper.find('a[href="/guide"] svg').exists()).toBe(true);
  });

  it("marks Guide active on /guide", async () => {
    const { wrapper, router } = await setup();
    await router.push("/guide");
    await nextTick();
    expect(wrapper.get('a[href="/guide"]').classes()).toContain("sidebar__link--active");
    expect(wrapper.get('a[href="/settings"]').classes()).not.toContain("sidebar__link--active");
  });

  it("drops the open pull request query when Guide is opened", async () => {
    const { wrapper, router } = await setup();
    await router.push("/?pr=1:PR_1");
    await nextTick();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_1");
    await wrapper.get('a[href="/guide"]').trigger("click");
    await nextTick();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(router.currentRoute.value.path).toBe("/guide");
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("shows the account picker only with more than one account", async () => {
    const single = await setup({ accounts: [ACCOUNTS[0] as Account] });
    expect(single.wrapper.findComponent(PRismSelect).exists()).toBe(false);

    const { wrapper, accounts } = await setup();
    const select = wrapper.getComponent(PRismSelect);
    expect(select.props("ariaLabel")).toBe("Account");
    expect(select.props("options")).toEqual([
      { value: "all", label: "All accounts" },
      { value: "1", label: "Personal" },
      { value: "2", label: "Work" },
    ]);
    expect(wrapper.get('button[aria-label="Account"]').text()).toContain("All accounts");
    select.vm.$emit("update:modelValue", "2");
    await nextTick();
    expect(accounts.selectedId).toBe(2);
    expect(window.localStorage.getItem("prism:accounts:selected")).toBe("2");
  });

  it("hides the Views group when there are none", async () => {
    const { wrapper } = await setup({ views: [] });
    expect(wrapper.text()).not.toContain("Views");
  });

  it("uses the shared logo", async () => {
    const { wrapper } = await setup();
    expect(wrapper.findAllComponents(PRismLogo)).toHaveLength(1);
    expect(wrapper.find(".sidebar__brand svg.sidebar__logo").exists()).toBe(true);
  });

  it("puts commas in counts above 999", async () => {
    const rows = Array.from({ length: 1_000 }, (_, index) =>
      makeTestRow({
        key: { account_id: 1, id: `PR_${index}` },
        is_new: true,
        lists: {
          authored: true,
          review_requested: false,
          assigned: false,
          involved: false,
          tracked: false,
        },
      }),
    );
    const { wrapper } = await setup({
      rows,
      views: [
        {
          id: "v1",
          name: "Everything",
          list: "all",
          query: "",
          group: "none",
          sort: "updated",
        },
      ],
    });
    expect(wrapper.get(".sidebar__new").text()).toBe("1,000");
    expect(wrapper.get('a[href="/list/authored"] .sidebar__count').text()).toBe("1,000");
    expect(wrapper.get('a[href="/view/v1"] .sidebar__count').text()).toBe("1,000");
  });

  it("hides zero counts until the first sync has finished", async () => {
    const row = makeTestRow({
      key: { account_id: 1, id: "PR_1" },
      is_new: true,
      lists: {
        authored: true,
        review_requested: false,
        assigned: false,
        involved: false,
        tracked: false,
      },
    });
    const firstSync: SyncStatus = {
      account_id: 1,
      phase: "syncing",
      last_synced_at: null,
      next_sync_at: null,
      progress: null,
      problem: null,
      unreadable: [],
      budget: null,
    };
    const { wrapper } = await setup({ rows: [row], statuses: [firstSync] });
    expect(wrapper.get('a[href="/list/authored"] .sidebar__count').text()).toBe("1");
    expect(wrapper.find('a[href="/list/review_requested"] .sidebar__count').exists()).toBe(
      false,
    );
    expect(wrapper.find('a[href="/view/v1"] .sidebar__count').exists()).toBe(false);

    useSyncStore().statuses = [{ ...firstSync, phase: "waiting", last_synced_at: 1_000_000 }];
    await nextTick();
    expect(wrapper.get('a[href="/list/review_requested"] .sidebar__count').text()).toBe("0");
    expect(wrapper.get('a[href="/view/v1"] .sidebar__count').text()).toBe("0");
  });

  it("keeps zero counts when a new revision is announced later", async () => {
    const { wrapper } = await setup({ rows: [] });
    expect(wrapper.get('a[href="/list/authored"] .sidebar__count').text()).toBe("0");
    expect(wrapper.get('a[href="/view/v1"] .sidebar__count').text()).toBe("0");

    const inbox = useInboxStore();
    inbox.announcedRevision = 2;
    await nextTick();
    expect(inbox.current).toBe(false);
    expect(wrapper.get('a[href="/list/authored"] .sidebar__count').text()).toBe("0");
    expect(wrapper.get('a[href="/view/v1"] .sidebar__count').text()).toBe("0");
  });

  it("hides zero counts until the inbox has loaded", async () => {
    const { wrapper } = await setup({ rows: [] });
    const inbox = useInboxStore();
    inbox.loaded = false;
    await nextTick();
    expect(wrapper.find('a[href="/list/authored"] .sidebar__count').exists()).toBe(false);
    expect(wrapper.find('a[href="/view/v1"] .sidebar__count').exists()).toBe(false);

    inbox.loaded = true;
    await nextTick();
    expect(wrapper.get('a[href="/list/authored"] .sidebar__count').text()).toBe("0");
    expect(wrapper.get('a[href="/view/v1"] .sidebar__count').text()).toBe("0");
  });

  it("keeps the lists in a scrollable column above the fixed foot", async () => {
    const { wrapper } = await setup();
    const lists = wrapper.get(".sidebar__lists");
    expect(lists.classes()).toContain("scroll");
    expect(lists.find('a[href="/"]').exists()).toBe(true);
    expect(lists.find('a[href="/view/v1"]').exists()).toBe(true);
    const foot = wrapper.get(".sidebar__foot");
    expect(foot.find('a[href="/archive"]').exists()).toBe(true);
    expect(foot.find('a[href="/view/v1"]').exists()).toBe(false);
  });
});
