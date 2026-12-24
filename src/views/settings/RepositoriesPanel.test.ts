import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, Repository } from "@/api/types";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useAccountsStore } from "@/stores/accounts";
import { useToastStore } from "@/stores/toast";
import RepositoriesPanel from "./RepositoriesPanel.vue";

const backendMock = vi.hoisted(() => ({
  listRepositories: vi.fn<(accountId: number) => Promise<Repository[]>>(),
  refreshRepositories: vi.fn<(accountId: number) => Promise<Repository[]>>(),
  trackRepository: vi.fn<
    (accountId: number, owner: string, name: string, tracked: boolean) => Promise<void>
  >(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const ACCOUNTS: Account[] = [
  { id: 1, login: "ada", label: "Personal", avatar_url: null, scopes: [] },
  { id: 2, login: "ben", label: "Work", avatar_url: null, scopes: [] },
];

function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  const promise = new Promise<T>((res) => {
    resolve = res;
  });
  return { promise, resolve };
}

async function setup(accounts: Account[] = ACCOUNTS) {
  const pinia = createPinia();
  setActivePinia(pinia);
  useAccountsStore().accounts = accounts;
  const wrapper = mount(RepositoriesPanel, {
    global: { plugins: [pinia] },
    attachTo: document.body,
  });
  return { wrapper, pinia };
}

describe("RepositoriesPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.listRepositories.mockResolvedValue([]);
    backendMock.refreshRepositories.mockResolvedValue([]);
    backendMock.trackRepository.mockResolvedValue(undefined);
  });

  it("asks GitHub by itself when the stored list is empty and spins the refresh icon", async () => {
    const pending = deferred<Repository[]>();
    backendMock.refreshRepositories.mockReturnValueOnce(pending.promise);
    const { wrapper } = await setup();
    await flushPromises();
    expect(backendMock.listRepositories).toHaveBeenCalledWith(1);
    expect(backendMock.refreshRepositories).toHaveBeenCalledWith(1);
    expect(wrapper.text()).toContain("Asking GitHub for your repositories");
    const refresh = wrapper.get('button[aria-label="Refresh repositories"]');
    expect(refresh.attributes("aria-disabled")).toBe("true");
    expect(refresh.attributes("aria-busy")).toBe("true");
    expect(refresh.get(".icon").classes()).toContain("icon--spin");
    pending.resolve([
      { owner: "acme", name: "web", is_private: false, is_tracked: false },
    ]);
    await flushPromises();
    expect(wrapper.text()).not.toContain("Asking GitHub for your repositories");
    expect(wrapper.text()).toContain("acme/web");
    expect(
      wrapper.get('button[aria-label="Refresh repositories"] .icon').classes(),
    ).not.toContain("icon--spin");
  });

  it("shows the account choice only with more than one account", async () => {
    const two = await setup(ACCOUNTS);
    expect(two.wrapper.find(".select").exists()).toBe(true);
    two.wrapper.unmount();
    const one = await setup([ACCOUNTS[0] as Account]);
    expect(one.wrapper.find(".select").exists()).toBe(false);
  });

  it("offers to track an owner/name that is not in the list, and goes back to the search", async () => {
    backendMock.listRepositories.mockResolvedValueOnce([
      { owner: "acme", name: "web", is_private: false, is_tracked: true },
    ]);
    const { wrapper } = await setup();
    await flushPromises();
    const input = wrapper.get('input[aria-label="Find a repository, or type owner/name"]');
    await input.setValue("vuejs/core");
    const row = wrapper.findAll(".option").find((option) =>
      option.text().includes("vuejs/core"),
    );
    expect(row).toBeDefined();
    const track = row?.findAll("button").find((button) => button.text() === "Track");
    expect(track).toBeDefined();
    await track?.trigger("click");
    await flushPromises();
    expect(backendMock.trackRepository).toHaveBeenCalledWith(1, "vuejs", "core", true);
    expect(document.activeElement).toBe(input.element);
    wrapper.unmount();
  });

  it("leaves a switched repository in its place until the search changes", async () => {
    backendMock.listRepositories.mockResolvedValueOnce([
      { owner: "acme", name: "web", is_private: false, is_tracked: true },
      { owner: "acme", name: "api", is_private: false, is_tracked: false },
      { owner: "acme", name: "docs", is_private: false, is_tracked: false },
    ]);
    const { wrapper } = await setup();
    await flushPromises();
    const names = () => wrapper.findAll(".option").map((option) => option.text());
    const before = names();
    expect(before).toEqual(["acme/web", "acme/api", "acme/docs"]);
    await wrapper.get('button[aria-label="Track acme/docs"]').trigger("click");
    await flushPromises();
    expect(names()).toEqual(before);
    expect(wrapper.get('button[aria-label="Track acme/docs"]').classes()).toContain("on");
    await wrapper.get("input").setValue("acme");
    expect(names()).toEqual(["acme/docs", "acme/web", "acme/api"]);
    wrapper.unmount();
  });

  it("puts a switch back and shows a toast when tracking fails", async () => {
    backendMock.listRepositories.mockResolvedValueOnce([
      { owner: "acme", name: "web", is_private: false, is_tracked: false },
    ]);
    backendMock.trackRepository.mockRejectedValueOnce(new Error("offline"));
    const { wrapper } = await setup();
    const toast = useToastStore();
    await flushPromises();
    const toggle = wrapper.get('button[aria-label="Track acme/web"]');
    expect(toggle.classes()).not.toContain("on");
    await toggle.trigger("click");
    await flushPromises();
    expect(wrapper.get('button[aria-label="Track acme/web"]').classes()).not.toContain("on");
    expect(toast.toasts.at(-1)?.variant).toBe("danger");
  });

  it("says no repositories yet with an empty search and nothing matches only after a search", async () => {
    const { wrapper } = await setup();
    await flushPromises();
    expect(wrapper.text()).toContain(
      "No repositories yet. Type owner/name to track one.",
    );
    expect(wrapper.text()).not.toContain("Nothing matches");
    expect(wrapper.find(".options__title").exists()).toBe(false);

    wrapper.unmount();
    backendMock.listRepositories.mockResolvedValueOnce([
      { owner: "acme", name: "web", is_private: false, is_tracked: true },
    ]);
    const searched = await setup();
    await flushPromises();
    const input = searched.wrapper.get('input[aria-label="Find a repository, or type owner/name"]');
    await input.setValue("zzz");
    expect(searched.wrapper.text()).toContain(
      "Nothing matches. Type owner/name to track a repository that isn't in the list.",
    );
  });

  it("reaches the repository search with / and shows the hint", async () => {
    const { wrapper } = await setup();
    await flushPromises();
    const input = wrapper.get("input[data-search-input]");
    expect(input.attributes("data-search-input")).toBeDefined();
    expect(wrapper.get("kbd").text()).toBe("/");
  });

  it("shows a group head only above its own repositories", async () => {
    backendMock.listRepositories.mockResolvedValueOnce([
      { owner: "acme", name: "web", is_private: false, is_tracked: true },
    ]);
    const { wrapper } = await setup();
    await flushPromises();
    const heads = wrapper.findAll(".options__title").map((head) => head.text());
    expect(heads).toHaveLength(1);
    expect(heads[0]).toContain("Tracked");
    expect(wrapper.text()).not.toContain("Others");
  });

  it.each([
    { name: "nothing is tracked", tracked: false, heads: ["Your repositories2"] },
    { name: "one is tracked", tracked: true, heads: ["Tracked1", "Others1"] },
  ])("names the groups when $name", async ({ tracked, heads }) => {
    backendMock.listRepositories.mockResolvedValueOnce([
      { owner: "acme", name: "web", is_private: false, is_tracked: tracked },
      { owner: "acme", name: "api", is_private: false, is_tracked: false },
    ]);
    const { wrapper } = await setup();
    await flushPromises();
    expect(wrapper.findAll(".options__title").map((head) => head.text())).toEqual(heads);
    wrapper.unmount();
  });

  it("names a private repository lock Private for screen readers and on hover", async () => {
    backendMock.listRepositories.mockResolvedValueOnce([
      { owner: "acme", name: "web", is_private: true, is_tracked: true },
    ]);
    const { wrapper } = await setup();
    await flushPromises();
    const lock = wrapper.get('[role="img"][aria-label="Private"]');
    expect(lock.classes()).toContain("repo-lock");
    expect(
      wrapper.findAllComponents(PRismTooltip).some((tooltip) => tooltip.props("text") === "Private"),
    ).toBe(true);
  });
});
