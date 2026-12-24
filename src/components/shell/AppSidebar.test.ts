import { defineComponent, h, nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, Inbox, Row, Settings } from "@/api/types";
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

async function setup(options: { accounts?: Account[]; rows?: Row[]; views?: Settings["views"] } = {}) {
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
  useSyncStore().statuses = [];
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: Empty },
      { path: "/activity", component: Empty },
      { path: "/archive", component: Empty },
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

  it("has links to Activity, Archive and Settings", async () => {
    const { wrapper } = await setup();
    expect(wrapper.find('a[href="/activity"]').exists()).toBe(true);
    expect(wrapper.find('a[href="/archive"]').exists()).toBe(true);
    expect(wrapper.find('a[href="/settings"]').exists()).toBe(true);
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
});
