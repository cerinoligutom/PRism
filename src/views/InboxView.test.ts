import { defineComponent, h, nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, Inbox, Row, Settings, SyncStatus } from "@/api/types";
import { makeTestAsk, makeTestPerson, makeTestRow } from "@/lib/testFixtures";
import { SECTION_ORDER } from "@/lib/sections";

import { backendMock } from "@/testing/backendMock";

vi.mock("@/api", async () => {
  const { backendMock } = await import("@/testing/backendMock");
  return { backend: backendMock };
});

import { useAccountsStore } from "@/stores/accounts";
import { useAppearanceStore } from "@/stores/appearance";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";
import { useSyncStore } from "@/stores/sync";
import InboxView from "./InboxView.vue";

const Empty = defineComponent({ render: () => h("div") });
const NOW = Math.floor(Date.now() / 1000);
const DAY = 86_400;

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
  tray_icon: true,
  tray_menu: { layout: "folded", full_rows: false, row_end: "place", limit: 15 },
  told_it_keeps_running: false,
  last_seen_version: null,
};

function makeRows(): Row[] {
  return [
    makeTestRow({
      key: { account_id: 1, id: "a" },
      title: "First PR",
      section: "needs_reply",
      is_yours: true,
      is_new: true,
      author: makeTestPerson("you"),
      updated_at: NOW - 3600,
      asks: [
        makeTestAsk({
          key: "reply-1",
          kind: "reply",
          is_new: true,
          thread: "t1",
          path: "src/worker.rs",
          line: 12,
          excerpt: "Could you check this?",
        }),
        makeTestAsk({ key: "reply-2", kind: "mention", is_new: false }),
        makeTestAsk({ key: "reply-3", kind: "thread", is_new: false }),
      ],
    }),
    makeTestRow({
      key: { account_id: 1, id: "b" },
      title: "Second PR",
      section: "waiting",
      is_new: false,
      updated_at: NOW - 7200,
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

function status(overrides: Partial<SyncStatus> = {}): SyncStatus {
  return {
    account_id: 1,
    phase: "waiting",
    last_synced_at: NOW - 20,
    next_sync_at: NOW + 40,
    progress: null,
    problem: null,
    unreadable: [],
    budget: null,
    ...overrides,
  };
}

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

async function setup(options: {
  rows?: Row[];
  statuses?: SyncStatus[];
  path?: string;
  loaded?: boolean;
} = {}) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const accounts = useAccountsStore();
  accounts.accounts = [ACCOUNT];
  const inbox = useInboxStore();
  const inboxValue: Inbox = {
    revision: 1,
    rows: options.rows ?? makeRows(),
    new_count: 1,
  };
  inbox.inbox = inboxValue;
  inbox.loaded = options.loaded ?? true;
  const settings = useSettingsStore();
  settings.settings = SETTINGS;
  settings.loaded = true;
  useAppearanceStore().density = "comfortable";
  const sync = useSyncStore();
  sync.statuses = options.statuses ?? [status()];
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: Empty },
      { path: "/list/:name", component: Empty },
    ],
  });
  await router.push(options.path ?? "/");
  await router.isReady();
  const wrapper = mount(InboxView, {
    attachTo: document.body,
    global: { plugins: [pinia, router] },
  });
  await nextTick();
  return { wrapper, router, inbox, settings, sync, accounts };
}

function sectionTitleFor(wrapper: ReturnType<typeof mount>, title: string): string | null {
  for (const section of wrapper.findAll("section[data-row-group]")) {
    if (section.text().includes(title)) {
      return section.get("h2").text();
    }
  }
  return null;
}

describe("InboxView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    document.body.innerHTML = "";
    window.localStorage.clear();
    backendMock.openUrl.mockResolvedValue(undefined);
    backendMock.archive.mockResolvedValue(undefined);
    backendMock.githubAccessUrl.mockResolvedValue("https://github.com/settings/applications");
    backendMock.saveSettings.mockImplementation(async (settings) => settings);
  });

  it("keeps focus on the same pull request when a sync moves it to another section", async () => {
    const { wrapper, inbox } = await setup();
    const title = wrapper.get("[data-row-title]");
    (title.element as HTMLElement).focus();
    const moved = makeRows().map((row) =>
      row.key.id === "a" ? { ...row, section: "waiting" as const } : row,
    );
    inbox.inbox = { revision: 2, rows: moved, new_count: 1 };
    await nextTick();
    await settle();
    await nextTick();
    const active = document.activeElement as HTMLElement | null;
    expect(active?.textContent?.trim()).toBe("First PR");
    expect(active?.closest("section")?.textContent).toContain("Waiting for review");
    wrapper.unmount();
  });

  it("moves focus to the row in the same position when a sync removes the focused row", async () => {
    const { wrapper, inbox } = await setup();
    const title = wrapper.get("[data-row-title]");
    (title.element as HTMLElement).focus();
    const remaining = makeRows().filter((row) => row.key.id !== "a");
    inbox.inbox = { revision: 2, rows: remaining, new_count: 1 };
    await nextTick();
    await settle();
    await nextTick();
    expect((document.activeElement as HTMLElement | null)?.textContent?.trim()).toBe(
      "Second PR",
    );
    wrapper.unmount();
  });

  it("leaves the search field focused when a sync changes rows", async () => {
    const { wrapper, inbox } = await setup();
    const input = wrapper.get("[data-search-input]");
    (input.element as HTMLElement).focus();
    const remaining = makeRows().filter((row) => row.key.id !== "a");
    inbox.inbox = { revision: 2, rows: remaining, new_count: 1 };
    await nextTick();
    await settle();
    await nextTick();
    expect(document.activeElement).toBe(input.element);
    wrapper.unmount();
  });

  it("shows the summary, sections, rows, asks and stats", async () => {
    const { wrapper } = await setup();
    expect(wrapper.get(".page-head__title").text()).toBe("Inbox");
    expect(wrapper.get(".page-head__summary").text()).toBe("1 needs you, 1 waits for others");
    const headings = wrapper
      .findAll("section[data-row-group] > header h2")
      .map((heading) => heading.text());
    expect(headings.some((text) => text.includes("Needs your reply"))).toBe(true);
    expect(headings.some((text) => text.includes("Waiting for review or checks"))).toBe(true);
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "First PR",
      "Second PR",
    ]);
    expect(wrapper.findAll("button.ask:not(.ask__more)")).toHaveLength(2);
    expect(wrapper.get("button.ask__more").text()).toBe("1 more");
    expect(wrapper.get(".empties").text()).toBe(
      "Empty: Needs your review, Needs action, Ready to merge, Needs your teams' review, Your drafts and Merging",
    );
    wrapper.unmount();
  });

  it("shows the friendly line and names empty sections", async () => {
    const waiting = makeRows()[1];
    if (waiting === undefined) return;
    const { wrapper } = await setup({ rows: [waiting] });
    expect(wrapper.get(".list__friendly").text()).toBe("Nothing needs you right now");
    expect(wrapper.get(".empties").text()).toBe(
      "Empty: Needs your reply, Needs your review, Needs action, Ready to merge, Needs your teams' review, Your drafts and Merging",
    );
    expect(wrapper.get(".page-head__summary").text()).toBe("1 waits for others");
    wrapper.unmount();
  });

  it("shows first sync loading when there are no rows yet", async () => {
    const { wrapper } = await setup({
      rows: [],
      statuses: [status({ last_synced_at: null, progress: { done: 12, total: 30 } })],
    });
    expect(wrapper.text()).toContain("Getting your pull requests from GitHub");
    expect(wrapper.get(".empty__progress-text").text()).toBe("12 of 30 pull requests");
    expect(wrapper.get('[role="progressbar"]').attributes("aria-valuenow")).toBe("12");
    wrapper.unmount();
  });

  it("shows the empty inbox after a sync", async () => {
    const { wrapper } = await setup({ rows: [] });
    expect(wrapper.text()).toContain("No open pull requests");
    expect(wrapper.text()).toContain(
      "The ones you write, review or are mentioned in show up here.",
    );
    wrapper.unmount();
  });

  it("folds old rows and sections, remembering what was folded", async () => {
    const rows = makeRows();
    rows.push(
      makeTestRow({
        key: { account_id: 1, id: "old" },
        title: "Old PR",
        section: "waiting",
        updated_at: NOW - 40 * DAY,
        is_new: false,
      }),
    );
    const { wrapper } = await setup({ rows });
    expect(wrapper.text()).not.toContain("Old PR");
    expect(wrapper.get(".inbox-section__older").text()).toContain(
      "1 more without an update in 30 days",
    );
    await wrapper.get(".inbox-section__older button").trigger("click");
    expect(wrapper.text()).toContain("Old PR");

    const toggles = wrapper.findAll(".group-head__toggle");
    const waitingToggle = toggles.find((button) => button.text().includes("Waiting for review"));
    await waitingToggle?.trigger("click");
    await nextTick();
    expect(wrapper.text()).not.toContain("Old PR");
    expect(JSON.parse(window.localStorage.getItem("prism:inbox:folded") ?? "[]")).toEqual([
      "waiting",
    ]);
    wrapper.unmount();
  });

  it("shows what a search finds, however old it is", async () => {
    const forgotten = makeTestRow({
      key: { account_id: 1, id: "old" },
      title: "Forgotten PR",
      section: "waiting",
      updated_at: NOW - 40 * DAY,
      is_new: false,
    });
    const { wrapper } = await setup({ rows: [...makeRows(), forgotten] });
    expect(wrapper.find(".inbox-section__older").exists()).toBe(true);

    await wrapper.get("[data-search-input]").setValue("forgotten");
    await nextTick();
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Forgotten PR",
    ]);
    expect(wrapper.find(".inbox-section__older").exists()).toBe(false);
    wrapper.unmount();
  });

  it("filters rows with the search field and shows the clear search state", async () => {
    const { wrapper } = await setup();
    const input = wrapper.get("[data-search-input]");
    await input.setValue("second");
    await nextTick();
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Second PR",
    ]);

    await input.setValue("nothing matches this");
    await nextTick();
    expect(wrapper.text()).toContain("Nothing matches");
    const clear = wrapper.findAll("button").find((button) => button.text() === "Clear the search");
    await clear?.trigger("click");
    await nextTick();
    expect(wrapper.findAll("[data-row-title]")).toHaveLength(2);
    wrapper.unmount();
  });

  it("starts at the top after a search", async () => {
    const { wrapper } = await setup();
    wrapper.get(".list__scroll").element.scrollTop = 400;
    await wrapper.get("[data-search-input]").setValue("second");
    await nextTick();
    expect(wrapper.get(".list__scroll").element.scrollTop).toBe(0);
    wrapper.unmount();
  });

  it("opens the pane from a row title or an ask and closes it with its button", async () => {
    const { wrapper, router } = await setup();
    await wrapper.get("[data-row-title]").trigger("click");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:a");
    expect(router.currentRoute.value.query.ask).toBeUndefined();
    expect(wrapper.find(".page--split").exists()).toBe(true);
    expect(wrapper.get(".detail__title").text()).toBe("First PR");

    await wrapper.get('button[aria-label="Close"]').trigger("click");
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();

    const ask = wrapper.get("button.ask:not(.ask__more)");
    await ask.trigger("click");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:a");
    expect(router.currentRoute.value.query.ask).toBe("reply-1");
    wrapper.unmount();
  });

  it("opens GitHub when clicking with a modifier and archives from the hover actions", async () => {
    const { wrapper } = await setup();
    await wrapper.get("[data-row-title]").trigger("click", { ctrlKey: true });
    expect(backendMock.openUrl).toHaveBeenCalledWith(
      "https://github.com/acme/web/pull/1",
    );

    const ask = wrapper.get("button.ask:not(.ask__more)");
    await ask.trigger("click", { metaKey: true });
    expect(backendMock.openUrl).toHaveBeenCalledTimes(2);

    await wrapper.get("article.row").trigger("mouseenter");
    const openOnGitHub = wrapper.get('button[aria-label="Open on GitHub"]');
    await openOnGitHub.trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledTimes(3);
    expect(backendMock.openUrl).toHaveBeenLastCalledWith(
      "https://github.com/acme/web/pull/1",
    );
    const archive = wrapper.get('button[aria-label="Archive"]');
    await archive.trigger("click");
    await settle();
    expect(backendMock.archive).toHaveBeenCalledWith([{ account_id: 1, id: "a" }]);
    wrapper.unmount();
  });

  it("keeps the open row where it was shown until the pane closes", async () => {
    const { wrapper, inbox } = await setup();
    await wrapper.get("[data-row-title]").trigger("click");
    await settle();
    expect(sectionTitleFor(wrapper, "First PR")).toContain("Needs your reply");

    const moved = makeRows().map((row) =>
      row.key.id === "a" ? { ...row, section: "waiting" as const } : row,
    );
    inbox.inbox = { revision: 2, rows: moved, new_count: 1 };
    await nextTick();
    expect(sectionTitleFor(wrapper, "First PR")).toContain("Needs your reply");
    expect(sectionTitleFor(wrapper, "Second PR")).toContain("Waiting for review");

    await wrapper.get('button[aria-label="Close"]').trigger("click");
    await settle();
    await nextTick();
    expect(sectionTitleFor(wrapper, "First PR")).toContain("Waiting for review");
    wrapper.unmount();
  });

  it("keeps the order and the focus when the open row is archived", async () => {
    const rows = ["First", "Second", "Third", "Fourth"].map((title, index) =>
      makeTestRow({
        key: { account_id: 1, id: `pr-${index}` },
        number: index + 1,
        title,
        section: "needs_reply",
        updated_at: NOW - index * 60,
        asks: [makeTestAsk({ key: `ask-${index}`, at: NOW - index * 60 })],
      }),
    );
    const { wrapper, router, inbox } = await setup({ rows });
    const first = wrapper.get<HTMLElement>("[data-row-title]");
    first.element.focus();
    await first.trigger("click");
    await settle();

    // PRism answers first, and the new list comes a moment later.
    await wrapper.get('.detail button[aria-label="Archive"]').trigger("click");
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:pr-1");
    inbox.inbox = { revision: 2, rows: rows.slice(1), new_count: 0 };
    await nextTick();
    await settle();

    expect(wrapper.findAll("[data-row-title]").map((title) => title.text())).toEqual([
      "Second",
      "Third",
      "Fourth",
    ]);
    expect(document.activeElement?.textContent).toContain("Second");
    wrapper.unmount();
  });

  it("works the list out anew when the search changes while the pane is open", async () => {
    const { wrapper, inbox } = await setup();
    await wrapper.get("[data-row-title]").trigger("click");
    await settle();
    expect(sectionTitleFor(wrapper, "First PR")).toContain("Needs your reply");

    const moved = makeRows().map((row) =>
      row.key.id === "a" ? { ...row, section: "waiting" as const } : row,
    );
    inbox.inbox = { revision: 2, rows: moved, new_count: 1 };
    await nextTick();
    expect(sectionTitleFor(wrapper, "First PR")).toContain("Needs your reply");

    await wrapper.get("[data-search-input]").setValue("first");
    await nextTick();
    expect(sectionTitleFor(wrapper, "First PR")).toContain("Waiting for review");
    wrapper.unmount();
  });

  it("keeps showing the open row even when it leaves the inbox", async () => {
    const { wrapper, inbox } = await setup();
    await wrapper.get("[data-row-title]").trigger("click");
    await settle();
    const remaining = makeRows().filter((row) => row.key.id !== "a");
    inbox.inbox = { revision: 2, rows: remaining, new_count: 1 };
    await nextTick();
    expect(wrapper.text()).toContain("First PR");
    expect(wrapper.find(".detail").exists()).toBe(true);
    wrapper.unmount();
  });

  it("keeps loading through an announced change and the end of sync until rows arrive", async () => {
    const { wrapper, inbox, sync } = await setup({
      rows: [],
      statuses: [status({ last_synced_at: null })],
    });
    expect(wrapper.text()).toContain("Getting your pull requests from GitHub");

    inbox.announcedRevision = 2;
    await nextTick();
    expect(wrapper.text()).toContain("Getting your pull requests from GitHub");

    sync.statuses = [status()];
    await nextTick();
    expect(wrapper.text()).toContain("Getting your pull requests from GitHub");
    expect(wrapper.text()).not.toContain("No open pull requests");

    inbox.inbox = { revision: 2, rows: makeRows(), new_count: 1 };
    await nextTick();
    expect(wrapper.findAll("[data-row-title]")).toHaveLength(2);
    expect(wrapper.text()).not.toContain("Getting your pull requests from GitHub");
    wrapper.unmount();
  });

  it("keeps the summary for all rows, switches to matches while searching, and hides hints", async () => {
    const waiting = makeRows()[1];
    if (waiting === undefined) return;
    const secondWaiting = makeTestRow({
      key: { account_id: 1, id: "c" },
      title: "Third PR",
      section: "waiting",
      updated_at: NOW - 9000,
      is_new: false,
    });
    const { wrapper } = await setup({ rows: [waiting, secondWaiting] });
    expect(wrapper.get(".page-head__summary").text()).toBe("2 wait for others");
    expect(wrapper.find(".list__friendly").exists()).toBe(true);
    expect(wrapper.find(".empties").exists()).toBe(true);

    const input = wrapper.get("[data-search-input]");
    await input.setValue("second");
    await nextTick();
    expect(wrapper.get(".page-head__summary").text()).toBe("1 of 2 match");
    expect(wrapper.find(".list__friendly").exists()).toBe(false);
    expect(wrapper.find(".empties").exists()).toBe(false);

    await input.setValue("nothing");
    await nextTick();
    expect(wrapper.get(".page-head__summary").text()).toBe("0 of 2 match");
    expect(wrapper.find(".list__friendly").exists()).toBe(false);
    expect(wrapper.find(".empties").exists()).toBe(false);
    expect(wrapper.text()).toContain("Nothing matches");
    wrapper.unmount();
  });

  describe("with pull requests that the inbox doesn't show", () => {
    const involved = makeTestRow({
      key: { account_id: 1, id: "involved" },
      title: "Involved PR",
      section: null,
      is_new: false,
    });

    it("counts only the matches it shows", async () => {
      const { wrapper } = await setup({ rows: [...makeRows(), involved] });
      await wrapper.get("[data-search-input]").setValue("pr");
      await nextTick();
      expect(wrapper.findAll("[data-row-title]")).toHaveLength(2);
      expect(wrapper.get(".page-head__summary").text()).toBe("2 of 2 match");
      wrapper.unmount();
    });

    it("leaves out sections that are switched off", async () => {
      const { wrapper } = await setup();
      const summary = () => wrapper.get(".page-head__summary").text();
      expect(summary()).toBe("1 needs you, 1 waits for others");

      useSettingsStore().settings = {
        ...SETTINGS,
        sections: SETTINGS.sections.map(({ section }) => ({
          section,
          visible: section !== "waiting",
        })),
      };
      await nextTick();
      expect(summary()).toBe("1 needs you");

      await wrapper.get("[data-search-input]").setValue("pr");
      await nextTick();
      expect(summary()).toBe("1 of 1 match");
      wrapper.unmount();
    });

    it("points at the lists when only they have a match", async () => {
      const { wrapper } = await setup({ rows: [...makeRows(), involved] });
      await wrapper.get("[data-search-input]").setValue("involved");
      await nextTick();
      expect(wrapper.get(".page-head__summary").text()).toBe("0 of 2 match");
      expect(wrapper.get(".empty__title").text()).toBe("Nothing in the inbox matches");
      expect(wrapper.get(".empty__text").text()).toBe(
        "1 pull request in the lists on the left does.",
      );
      wrapper.unmount();
    });
  });

  it("shows no summary when there are no rows", async () => {
    const empty = await setup({ rows: [] });
    expect(empty.wrapper.find(".page-head__summary").exists()).toBe(false);
    empty.wrapper.unmount();

    const loading = await setup({
      rows: [],
      statuses: [status({ last_synced_at: null, progress: { done: 12, total: 30 } })],
    });
    expect(loading.wrapper.find(".page-head__summary").exists()).toBe(false);
    loading.wrapper.unmount();
  });

  it("points at the other lists when rows exist but none are in a shown section", async () => {
    const hidden = makeTestRow({
      key: { account_id: 1, id: "hidden" },
      title: "Involved PR",
      section: null,
      is_new: false,
      waiting: [],
      lists: {
        authored: false,
        review_requested: false,
        assigned: false,
        involved: true,
        tracked: false,
      },
    });
    const { wrapper } = await setup({ rows: [hidden] });
    expect(wrapper.text()).toContain("Nothing needs you right now");
    expect(wrapper.text()).toContain(
      "Your other pull requests are in the lists on the left.",
    );
    expect(wrapper.text()).not.toContain("No open pull requests");
    expect(wrapper.find(".list__friendly").exists()).toBe(false);
    expect(wrapper.find(".empties").exists()).toBe(false);
    wrapper.unmount();
  });

});
