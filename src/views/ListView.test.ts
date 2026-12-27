import { defineComponent, h, nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, Inbox, Row, Settings, View } from "@/api/types";
import { makeTestPerson, makeTestRow } from "@/lib/testFixtures";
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
import { useToastStore } from "@/stores/toast";
import AppSidebar from "@/components/shell/AppSidebar.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import ListView from "./ListView.vue";

const Empty = defineComponent({ render: () => h("div") });
const NOW = Math.floor(Date.now() / 1000);

const ACCOUNT: Account = {
  id: 1,
  login: "ada",
  label: "Personal",
  avatar_url: null,
  scopes: [],
};

const VIEW: View = {
  id: "v1",
  name: "Failing",
  list: "all",
  query: "is:failing",
  group: "none",
  sort: "updated",
};

function settings(views: View[] = [VIEW]): Settings {
  return {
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

function makeRows(): Row[] {
  const authored = {
    authored: true,
    review_requested: false,
    assigned: false,
    involved: true,
    tracked: false,
  };
  return [
    makeTestRow({
      key: { account_id: 1, id: "a" },
      title: "Failing web pull request",
      owner: "acme",
      repo: "web",
      number: 10,
      updated_at: NOW - 100,
      opened_at: NOW - 10,
      author: makeTestPerson("you"),
      checks: { state: "failed", total: 4, passed: 2, failed: 2, running: 0 },
      lists: authored,
    }),
    makeTestRow({
      key: { account_id: 1, id: "b" },
      title: "Draft pull request",
      owner: "acme",
      repo: "api",
      number: 11,
      status: "draft",
      updated_at: NOW - 50,
      opened_at: NOW - 100,
      author: makeTestPerson("you"),
      checks: { state: "passed", total: 3, passed: 3, failed: 0, running: 0 },
      lists: authored,
    }),
    makeTestRow({
      key: { account_id: 1, id: "c" },
      title: "Failing review request",
      owner: "acme",
      repo: "web",
      number: 12,
      updated_at: NOW - 10,
      opened_at: NOW - 50,
      author: makeTestPerson("emeka"),
      checks: { state: "failed", total: 4, passed: 1, failed: 3, running: 0 },
      lists: {
        authored: false,
        review_requested: true,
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

function dialogButton(text: string): HTMLButtonElement {
  const dialog = document.body.querySelector('[role="dialog"]');
  if (dialog === null) throw new Error("no dialog");
  const found = Array.from(dialog.querySelectorAll("button")).find(
    (button) => button.textContent?.trim() === text,
  );
  if (found === undefined) throw new Error(`no button ${text}`);
  return found;
}

function dialogInput(): HTMLInputElement {
  const dialog = document.body.querySelector('[role="dialog"]');
  const found = dialog?.querySelector("input");
  if (!(found instanceof HTMLInputElement)) throw new Error("no dialog input");
  return found;
}

/** Scrolls the page's list down, and says where it is after the change. */
async function scrolledAfter(
  wrapper: ReturnType<typeof mount>,
  change: () => Promise<unknown>,
): Promise<number> {
  const list = wrapper.get(".list__scroll").element;
  list.scrollTop = 400;
  await change();
  await settle();
  return wrapper.get(".list__scroll").element.scrollTop;
}

async function setup(
  path = "/list/authored",
  rows = makeRows(),
  options: { sidebar?: boolean; views?: View[] } = {},
) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const accounts = useAccountsStore();
  accounts.accounts = [ACCOUNT];
  const inbox = useInboxStore();
  const inboxValue: Inbox = { revision: 1, rows, new_count: 0 };
  inbox.inbox = inboxValue;
  inbox.loaded = true;
  const settingsStore = useSettingsStore();
  settingsStore.settings = settings(options.views);
  settingsStore.loaded = true;
  useAppearanceStore().density = "comfortable";
  useSyncStore().statuses = [];
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: Empty },
      { path: "/list/:name", name: "list", component: Empty },
      { path: "/view/:id", name: "view", component: Empty },
    ],
  });
  await router.push(path);
  await router.isReady();
  const Host = defineComponent({
    setup() {
      return () =>
        options.sidebar === true
          ? h("div", [h(AppSidebar), h(ListView)])
          : h(ListView);
    },
  });
  const wrapper = mount(Host, {
    attachTo: document.body,
    global: { plugins: [pinia, router] },
  });
  await nextTick();
  return { wrapper, router, inbox, settingsStore };
}

function selectControl(wrapper: ReturnType<typeof mount>, label: string) {
  const select = wrapper
    .findAllComponents(PRismSelect)
    .find((item) => item.props("ariaLabel") === label);
  if (select === undefined) throw new Error(`missing select ${label}`);
  return select;
}

describe("ListView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    document.body.innerHTML = "";
    window.localStorage.clear();
    backendMock.openUrl.mockResolvedValue(undefined);
    backendMock.archive.mockResolvedValue(undefined);
    backendMock.githubAccessUrl.mockResolvedValue("https://github.com/settings/applications");
    backendMock.saveSettings.mockImplementation(async (value) => value);
  });

  it("shows the list name, its rows, sort and group without Save as view", async () => {
    const { wrapper } = await setup();
    expect(wrapper.get(".page-head__title").text()).toBe("Authored by me");
    expect(wrapper.find(".page-head__summary").exists()).toBe(false);
    expect(wrapper.get(".group-head__title").text()).toBe("Pull requests");
    expect(wrapper.get(".group-head__count").text()).toBe("2");
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Draft pull request",
      "Failing web pull request",
    ]);
    expect(wrapper.findAll("button.chip")).toHaveLength(5);
    expect(selectControl(wrapper, "Sort pull requests").exists()).toBe(true);
    expect(selectControl(wrapper, "Group pull requests").exists()).toBe(true);
    expect(wrapper.findAll("button").some((button) => button.text() === "Save as view")).toBe(false);
    wrapper.unmount();
  });

  it.each([
    ["/list/authored", false],
    ["/list/authored?q=draft", true],
    ["/list/authored?sort=newest", true],
    ["/list/authored?group=repository", true],
    ["/list/authored?q=%20%20", false],
  ] as const)("shows Save as view on %s only when the state differs: %s", async (path, shown) => {
    const { wrapper } = await setup(path);
    const save = wrapper.findAll("button").find((button) => button.text() === "Save as view");
    expect(save !== undefined).toBe(shown);
    if (shown && save !== undefined) {
      const right = wrapper.get(".list__toolbar-right").element;
      const children = Array.from(right.children);
      const action = children.findIndex((child) => child === save.element);
      const sort = children.findIndex(
        (child) => child.querySelector('[aria-label="Sort pull requests"]') !== null,
      );
      expect(action).toBeGreaterThanOrEqual(0);
      expect(action).toBeLessThan(sort);
    }
    wrapper.unmount();
  });

  it.each([
    ["/view/v1", false],
    ["/view/v1?q=draft", true],
    ["/view/v1?sort=oldest", true],
    ["/view/v1?group=repository", true],
    ["/view/v1?q=%20is:failing%20", false],
  ] as const)("shows Update view on %s only when the state differs: %s", async (path, shown) => {
    const { wrapper } = await setup(path);
    const update = wrapper.findAll("button").find((button) => button.text() === "Update view");
    expect(update !== undefined).toBe(shown);
    expect(wrapper.find('button[aria-label="Rename view"]').exists()).toBe(true);
    expect(wrapper.find('button[aria-label="Delete view"]').exists()).toBe(true);
    if (shown && update !== undefined) {
      const right = wrapper.get(".list__toolbar-right").element;
      const children = Array.from(right.children);
      const action = children.findIndex((child) => child === update.element);
      const sort = children.findIndex(
        (child) => child.querySelector('[aria-label="Sort pull requests"]') !== null,
      );
      expect(action).toBeGreaterThanOrEqual(0);
      expect(action).toBeLessThan(sort);
    }
    wrapper.unmount();
  });

  it("shows and hides Save as view as each list difference comes and goes", async () => {
    const { wrapper } = await setup();
    const hasSave = () =>
      wrapper.findAll("button").some((button) => button.text() === "Save as view");
    expect(hasSave()).toBe(false);

    const search = wrapper.get("[data-search-input]");
    await search.setValue("draft");
    await settle();
    await nextTick();
    expect(hasSave()).toBe(true);
    await search.setValue("");
    await settle();
    await nextTick();
    expect(hasSave()).toBe(false);

    selectControl(wrapper, "Sort pull requests").vm.$emit("update:modelValue", "newest");
    await settle();
    await nextTick();
    expect(hasSave()).toBe(true);
    selectControl(wrapper, "Sort pull requests").vm.$emit("update:modelValue", "updated");
    await settle();
    await nextTick();
    expect(hasSave()).toBe(false);

    selectControl(wrapper, "Group pull requests").vm.$emit("update:modelValue", "repository");
    await settle();
    await nextTick();
    expect(hasSave()).toBe(true);
    selectControl(wrapper, "Group pull requests").vm.$emit("update:modelValue", "none");
    await settle();
    await nextTick();
    expect(hasSave()).toBe(false);
    wrapper.unmount();
  });

  it("doesn't save a view under a name that the sidebar already has", async () => {
    const { wrapper, settingsStore } = await setup("/list/authored?q=draft");
    const views = settingsStore.settings.views.length;
    const save = wrapper.findAll("button").find((button) => button.text() === "Save as view");
    await save?.trigger("click");
    await nextTick();
    await settle();
    const input = dialogInput();
    expect(input.value).toBe("");
    input.value = "authored by me";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    await nextTick();
    dialogButton("Save").click();
    await settle();
    expect(document.body.querySelector('[role="alert"]')?.textContent).toContain(
      "The sidebar already has this name.",
    );
    expect(settingsStore.settings.views).toHaveLength(views);
    wrapper.unmount();
  });

  it("shows and hides Update view as each view difference comes and goes", async () => {
    const { wrapper } = await setup("/view/v1");
    const hasUpdate = () =>
      wrapper.findAll("button").some((button) => button.text() === "Update view");
    expect(hasUpdate()).toBe(false);

    const search = wrapper.get("[data-search-input]");
    await search.setValue("is:failing draft");
    await settle();
    await nextTick();
    expect(hasUpdate()).toBe(true);
    // The view saves the trimmed search, so spaces around its own query are no change.
    await search.setValue("  is:failing  ");
    await settle();
    await nextTick();
    expect(hasUpdate()).toBe(false);

    selectControl(wrapper, "Sort pull requests").vm.$emit("update:modelValue", "oldest");
    await settle();
    await nextTick();
    expect(hasUpdate()).toBe(true);
    selectControl(wrapper, "Sort pull requests").vm.$emit("update:modelValue", "updated");
    await settle();
    await nextTick();
    expect(hasUpdate()).toBe(false);

    selectControl(wrapper, "Group pull requests").vm.$emit("update:modelValue", "repository");
    await settle();
    await nextTick();
    expect(hasUpdate()).toBe(true);
    selectControl(wrapper, "Group pull requests").vm.$emit("update:modelValue", "none");
    await settle();
    await nextTick();
    expect(hasUpdate()).toBe(false);
    wrapper.unmount();
  });

  it("filters through the route query and clears the search", async () => {
    const { wrapper, router } = await setup();
    const input = wrapper.get("[data-search-input]");
    await input.setValue("draft");
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.q).toBe("draft");
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Draft pull request",
    ]);

    await input.setValue("nothing like this");
    await settle();
    await nextTick();
    expect(wrapper.text()).toContain("Nothing matches");
    const clear = wrapper
      .findAll("button")
      .find((button) => button.text() === "Clear the search");
    await clear?.trigger("click");
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.q).toBe("");
    expect(wrapper.findAll("[data-row-title]")).toHaveLength(2);
    wrapper.unmount();
  });

  it("puts sort and group in the route query and lets Back restore them", async () => {
    const { wrapper, router } = await setup();
    const sort = selectControl(wrapper, "Sort pull requests");
    sort.vm.$emit("update:modelValue", "newest");
    await settle();
    expect(router.currentRoute.value.query.sort).toBe("newest");
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Failing web pull request",
      "Draft pull request",
    ]);

    const group = selectControl(wrapper, "Group pull requests");
    group.vm.$emit("update:modelValue", "repository");
    await settle();
    expect(router.currentRoute.value.query.group).toBe("repository");
    const groups = wrapper.findAll("section.list-group");
    expect(groups.map((item) => item.get(".group-head__name").text())).toEqual([
      "acme/api",
      "acme/web",
    ]);
    expect(groups.map((item) => item.get(".group-head__count").text())).toEqual(["1", "1"]);

    router.back();
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.group).toBe("none");
    expect(router.currentRoute.value.query.sort).toBe("newest");
    wrapper.unmount();
  });

  it.each([
    ["another list", "/list/involved"],
    ["a search", "/list/authored?q=pull"],
    ["another order", "/list/authored?sort=newest"],
    ["another grouping", "/list/authored?group=repository"],
  ] as const)("starts at the top after %s", async (_change, path) => {
    const { wrapper, router } = await setup();
    expect(await scrolledAfter(wrapper, () => router.push(path))).toBe(0);
    wrapper.unmount();
  });

  it("stays where it is when a pull request opens", async () => {
    const { wrapper, router } = await setup();
    expect(await scrolledAfter(wrapper, () => router.push("/list/authored?pr=1:a"))).toBe(400);
    wrapper.unmount();
  });

  it("folds repositories and remembers them for every list", async () => {
    const { wrapper } = await setup("/list/authored?group=repository");
    const webGroup = wrapper
      .findAll("section.list-group")
      .find((item) => item.get(".group-head__name").text() === "acme/web");
    if (webGroup === undefined) throw new Error("missing acme/web group");
    expect(webGroup.get(".group-head__toggle").attributes("aria-expanded")).toBe("true");
    await webGroup.get(".group-head__toggle").trigger("click");
    await nextTick();
    expect(webGroup.get(".group-head__toggle").attributes("aria-expanded")).toBe("false");
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Draft pull request",
    ]);
    expect(JSON.parse(window.localStorage.getItem("prism:lists:folded") ?? "[]")).toEqual([
      "acme/web",
    ]);
    wrapper.unmount();

    const second = await setup("/list/review_requested?group=repository");
    const remembered = second.wrapper.get("section.list-group");
    expect(remembered.get(".group-head__name").text()).toBe("acme/web");
    expect(remembered.get(".group-head__toggle").attributes("aria-expanded")).toBe("false");
    expect(second.wrapper.findAll("[data-row-title]")).toHaveLength(0);
    await remembered.get(".group-head__toggle").trigger("click");
    await nextTick();
    expect(second.wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Failing review request",
    ]);
    expect(JSON.parse(window.localStorage.getItem("prism:lists:folded") ?? "[]")).toEqual([]);
    second.wrapper.unmount();
  });

  it("shows Open all in every group and keeps the grouped summary", async () => {
    const { wrapper } = await setup("/list/authored?group=repository");
    const groups = wrapper.findAll("section.list-group");
    expect(groups).toHaveLength(2);
    expect(wrapper.get(".page-head__summary").text()).toBe("2 pull requests");
    expect(wrapper.findAll("[data-open-all]")).toHaveLength(4);
    wrapper.unmount();
  });

  it("gives a list without groups the title Pull requests and no summary", async () => {
    const { wrapper } = await setup("/list/authored");
    expect(wrapper.findAll("[data-row-group]")).toHaveLength(1);
    expect(wrapper.get(".group-head__title").text()).toBe("Pull requests");
    expect(wrapper.get(".group-head__count").text()).toBe("2");
    expect(wrapper.find(".group-head__toggle").exists()).toBe(false);
    expect(wrapper.find(".page-head__summary").exists()).toBe(false);
    wrapper.unmount();
  });

  it("toggles filter chips in the search text", async () => {
    const { wrapper, router } = await setup();
    const failing = wrapper.get('button[aria-label="Failing (is:failing)"]');
    await failing.trigger("click");
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.q).toBe("is:failing");
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Failing web pull request",
    ]);

    await wrapper.get('button[aria-label="Failing (is:failing)"]').trigger("click");
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.q).toBe("");
    wrapper.unmount();
  });

  it("saves the current list as a view, opens it and focuses its sidebar link", async () => {
    const { wrapper, router, settingsStore } = await setup(
      "/list/authored?sort=newest&group=repository&q=failing",
      makeRows(),
      { sidebar: true },
    );
    const toast = useToastStore();
    const save = wrapper.findAll("button").find((button) => button.text() === "Save as view");
    await save?.trigger("click");
    await nextTick();
    await settle();
    const input = dialogInput();
    input.value = "My failing view";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    await nextTick();
    dialogButton("Save").click();
    await settle();
    await nextTick();
    await settle();
    const views = settingsStore.settings.views;
    expect(views).toHaveLength(2);
    const savedView = views[1];
    if (savedView === undefined) throw new Error("missing saved view");
    expect(savedView).toMatchObject({
      name: "My failing view",
      list: "authored",
      query: "failing",
      sort: "newest",
      group: "repository",
    });
    expect(router.currentRoute.value.path).toBe(`/view/${savedView.id}`);
    const link = wrapper.get(`a[href="/view/${savedView.id}"]`);
    expect(link.attributes("aria-current")).toBe("page");
    expect(document.activeElement).toBe(link.element);
    expect(toast.toasts[0]).toMatchObject({ message: "View saved", variant: "success" });
    wrapper.unmount();
  });

  it("updates a saved view and moves the focus to Rename view", async () => {
    const { wrapper, settingsStore } = await setup("/view/v1");
    expect(wrapper.get(".page-head__title").text()).toBe("Failing");
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Failing review request",
      "Failing web pull request",
    ]);

    selectControl(wrapper, "Sort pull requests").vm.$emit("update:modelValue", "oldest");
    await settle();
    await nextTick();
    const update = wrapper.findAll("button").find((button) => button.text() === "Update view");
    if (update === undefined) throw new Error("missing Update view");
    (update.element as HTMLElement).focus();
    await update.trigger("click");
    await settle();
    await nextTick();
    expect(settingsStore.settings.views[0]?.sort).toBe("oldest");
    expect(
      wrapper.findAll("button").some((button) => button.text() === "Update view"),
    ).toBe(false);
    expect(document.activeElement).toBe(
      wrapper.get('button[aria-label="Rename view"]').element,
    );
    wrapper.unmount();
  });

  it("renames a saved view from the rename icon", async () => {
    const { wrapper, settingsStore } = await setup("/view/v1");
    await wrapper.get('button[aria-label="Rename view"]').trigger("click");
    await nextTick();
    await settle();
    const input = dialogInput();
    input.value = "Still failing";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    await nextTick();
    dialogButton("Rename").click();
    await settle();
    await nextTick();
    expect(settingsStore.settings.views[0]?.name).toBe("Still failing");
    expect(wrapper.get(".page-head__title").text()).toBe("Still failing");
    wrapper.unmount();
  });

  it("deletes a view of a sidebar list and focuses its active sidebar link", async () => {
    const { wrapper, router, settingsStore } = await setup("/view/v1", makeRows(), {
      sidebar: true,
      views: [{ ...VIEW, list: "authored" }],
    });
    const toast = useToastStore();
    await wrapper.get('button[aria-label="Delete view"]').trigger("click");
    await nextTick();
    await settle();
    const dialog = document.body.querySelector('[role="dialog"]');
    expect(dialog?.textContent).toContain("Delete Failing?");
    expect(dialog?.textContent).toContain("Its search and order will be lost.");
    expect(dialog?.textContent).not.toContain("Delete view?");
    dialogButton("Delete").click();
    await settle();
    await nextTick();
    await settle();
    expect(settingsStore.settings.views).toEqual([]);
    expect(router.currentRoute.value.path).toBe("/list/authored");
    const link = wrapper.get('a[href="/list/authored"]');
    expect(link.attributes("aria-current")).toBe("page");
    expect(document.activeElement).toBe(link.element);
    expect(toast.toasts[0]).toMatchObject({ message: "View deleted", variant: "success" });
    wrapper.unmount();
  });

  it("goes back to the button when a deletion is cancelled", async () => {
    const { wrapper, router, settingsStore } = await setup("/view/v1", makeRows(), {
      sidebar: true,
    });
    const button = wrapper.get('button[aria-label="Delete view"]');
    (button.element as HTMLElement).focus();
    await button.trigger("click");
    await nextTick();
    await settle();
    dialogButton("Cancel").click();
    await settle();
    await nextTick();
    await settle();
    expect(settingsStore.settings.views).toHaveLength(1);
    expect(router.currentRoute.value.path).toBe("/view/v1");
    expect(document.activeElement).toBe(button.element);
    wrapper.unmount();
  });

  it("deletes a view of All pull requests and goes to the inbox", async () => {
    const { wrapper, router, settingsStore } = await setup("/view/v1", makeRows(), {
      sidebar: true,
      views: [{ ...VIEW, list: "all" }],
    });
    await wrapper.get('button[aria-label="Delete view"]').trigger("click");
    await nextTick();
    await settle();
    dialogButton("Delete").click();
    await settle();
    await nextTick();
    await settle();
    expect(settingsStore.settings.views).toEqual([]);
    expect(router.currentRoute.value.path).toBe("/");
    const link = wrapper.get('a[href="/"]');
    expect(link.attributes("aria-current")).toBe("page");
    expect(document.activeElement).toBe(link.element);
    wrapper.unmount();
  });

  it("keeps loading until the inbox catches up with an announced change", async () => {
    const { wrapper, inbox } = await setup("/list/authored", []);
    expect(wrapper.text()).toContain("No open pull requests");

    inbox.announcedRevision = 2;
    await nextTick();
    expect(wrapper.text()).toContain("Getting your pull requests from GitHub");
    expect(wrapper.text()).not.toContain("No open pull requests");

    inbox.inbox = { revision: 2, rows: makeRows(), new_count: 0 };
    await nextTick();
    expect(wrapper.findAll("[data-row-title]")).toHaveLength(2);
    wrapper.unmount();
  });

  it("offers the way to the inbox when a saved view no longer exists", async () => {
    const { wrapper, router } = await setup("/view/missing");
    expect(wrapper.get(".page-head__title").text()).toBe("View");
    expect(wrapper.find(".page-head__summary").exists()).toBe(false);
    expect(wrapper.text()).toContain("This view doesn't exist any more");
    expect(wrapper.text()).not.toContain("This view doesn't exist any more.");
    expect(wrapper.find("[data-search-input]").exists()).toBe(false);
    expect(wrapper.find(".list__toolbar").exists()).toBe(false);
    const link = wrapper.get("a");
    expect(link.text()).toBe("Go to the inbox");
    expect(link.attributes("href")).toBe("/");
    await link.trigger("click");
    await settle();
    await nextTick();
    expect(router.currentRoute.value.path).toBe("/");
    wrapper.unmount();
  });

  it.each([
    ["authored", "The ones you write show up here."],
    ["review_requested", "The ones you or your teams are asked to review show up here."],
    ["assigned", "The ones assigned to you show up here."],
    ["involved", "The ones you write, review or are mentioned in show up here."],
    ["tracked", "The open ones of the repositories you track show up here."],
    ["all", "The ones you write, review or are mentioned in show up here."],
  ] as const)("explains why the %s list is empty", async (name, text) => {
    const { wrapper } = await setup(`/list/${name}`, []);
    expect(wrapper.text()).toContain(text);
    expect(wrapper.text()).not.toContain("Nothing matches");
    wrapper.unmount();
  });

  it("explains an empty saved view without saying nothing matches", async () => {
    const passing = makeTestRow({
      key: { account_id: 1, id: "passing" },
      title: "Passing pull request",
      owner: "acme",
      repo: "api",
      number: 11,
      status: "draft",
      checks: { state: "passed", total: 3, passed: 3, failed: 0, running: 0 },
      lists: {
        authored: true,
        review_requested: false,
        assigned: false,
        involved: true,
        tracked: false,
      },
    });
    const { wrapper } = await setup("/view/v1", [passing]);
    expect(wrapper.text()).toContain("The ones that fit this view show up here.");
    expect(wrapper.text()).not.toContain("Nothing matches");

    await wrapper.get("[data-search-input]").setValue("nothing like this");
    await settle();
    await nextTick();
    expect(wrapper.text()).toContain("Nothing matches");
    wrapper.unmount();
  });

  it("keeps the open row at its place while the pane is open", async () => {
    const { wrapper, inbox } = await setup("/list/authored");
    const titles = wrapper.findAll("[data-row-title]");
    expect(titles.map((item) => item.text())).toEqual([
      "Draft pull request",
      "Failing web pull request",
    ]);
    await titles[1]?.trigger("click");
    await settle();
    const rows = makeRows().map((row) =>
      row.key.id === "a" ? { ...row, updated_at: NOW + 100 } : row,
    );
    inbox.inbox = { revision: 2, rows, new_count: 0 };
    await nextTick();
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Draft pull request",
      "Failing web pull request",
    ]);
    await wrapper.get('button[aria-label="Close"]').trigger("click");
    await settle();
    await nextTick();
    expect(wrapper.findAll("[data-row-title]").map((item) => item.text())).toEqual([
      "Failing web pull request",
      "Draft pull request",
    ]);
    wrapper.unmount();
  });
});
