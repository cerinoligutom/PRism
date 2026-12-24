import { defineComponent, h, nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, Inbox, Row, Settings } from "@/api/types";
import { makeTestAsk, makeTestPerson, makeTestRow } from "@/lib/testFixtures";
import { SECTION_ORDER } from "@/lib/sections";

const backendMock = vi.hoisted(() => ({
  openUrl: vi.fn<(url: string) => Promise<void>>(),
  archive: vi.fn<() => Promise<void>>(),
  githubAccessUrl: vi.fn<() => Promise<string>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useAccountsStore } from "@/stores/accounts";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";
import InboxView from "./InboxView.vue";

const Empty = defineComponent({ render: () => h("div") });

const ACCOUNT: Account = {
  id: 1,
  login: "ada",
  label: "Personal",
  avatar_url: null,
  scopes: [],
};

const SETTINGS: Settings = {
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
  last_seen_version: null,
};

function rows(): Row[] {
  return [
    makeTestRow({
      key: { account_id: 1, id: "a" },
      title: "First PR",
      section: "needs_reply",
      is_yours: true,
      is_new: true,
      author: makeTestPerson("you"),
      asks: [makeTestAsk({ key: "ask-1", kind: "reply", is_new: true })],
    }),
    makeTestRow({
      key: { account_id: 1, id: "b" },
      title: "Second PR",
      section: "waiting",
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

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

async function setup() {
  const pinia = createPinia();
  setActivePinia(pinia);
  const accounts = useAccountsStore();
  accounts.accounts = [ACCOUNT];
  const inbox = useInboxStore();
  const inboxValue: Inbox = { revision: 1, rows: rows(), new_count: 1 };
  inbox.inbox = inboxValue;
  const settings = useSettingsStore();
  settings.settings = SETTINGS;
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: Empty },
      { path: "/list/:name", component: Empty },
    ],
  });
  await router.push("/");
  await router.isReady();
  const wrapper = mount(InboxView, { global: { plugins: [pinia, router] } });
  return { wrapper, router, pinia };
}

describe("InboxView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.openUrl.mockResolvedValue(undefined);
    backendMock.archive.mockResolvedValue(undefined);
    window.localStorage.clear();
  });

  it("shows the summary, sections with counts and row titles", async () => {
    const { wrapper } = await setup();
    expect(wrapper.get(".list__title").text()).toBe("Inbox");
    expect(wrapper.get(".list__summary").text()).toBe("1 needs you, 1 waits for others");
    const headings = wrapper.findAll("h2").map((heading) => heading.text());
    expect(headings.some((text) => text.includes("Needs your reply"))).toBe(true);
    expect(headings.some((text) => text.includes("Waiting for review or checks"))).toBe(
      true,
    );
    expect(wrapper.findAll("button.inbox-row__title").map((button) => button.text())).toEqual([
      "First PR",
      "Second PR",
    ]);
  });

  it("opens the pane when a title is clicked and closes it again", async () => {
    const { wrapper, router } = await setup();
    const first = wrapper.findAll("button.inbox-row__title")[0];
    await first?.trigger("click");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:a");
    expect(wrapper.find(".page--split").exists()).toBe(true);
    expect(wrapper.get(".detail__title").text()).toBe("First PR");

    await wrapper.get('button[aria-label="Close detail pane"]').trigger("click");
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    expect(wrapper.find(".detail").exists()).toBe(false);
  });
});
