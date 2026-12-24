import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, Repository } from "@/api/types";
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
  const wrapper = mount(RepositoriesPanel, { global: { plugins: [pinia] } });
  return { wrapper, pinia };
}

describe("RepositoriesPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.listRepositories.mockResolvedValue([]);
    backendMock.refreshRepositories.mockResolvedValue([]);
    backendMock.trackRepository.mockResolvedValue(undefined);
  });

  it("asks GitHub by itself when the stored list is empty", async () => {
    const pending = deferred<Repository[]>();
    backendMock.refreshRepositories.mockReturnValueOnce(pending.promise);
    const { wrapper } = await setup();
    await flushPromises();
    expect(backendMock.listRepositories).toHaveBeenCalledWith(1);
    expect(backendMock.refreshRepositories).toHaveBeenCalledWith(1);
    expect(wrapper.text()).toContain("Asking GitHub for your repositories");
    pending.resolve([
      { owner: "acme", name: "web", is_private: false, is_tracked: false },
    ]);
    await flushPromises();
    expect(wrapper.text()).not.toContain("Asking GitHub for your repositories");
    expect(wrapper.text()).toContain("acme/web");
  });

  it("shows the account choice only with more than one account", async () => {
    const two = await setup(ACCOUNTS);
    expect(two.wrapper.find(".select").exists()).toBe(true);
    two.wrapper.unmount();
    const one = await setup([ACCOUNTS[0] as Account]);
    expect(one.wrapper.find(".select").exists()).toBe(false);
  });

  it("offers to track an owner/name that is not in the list", async () => {
    backendMock.listRepositories.mockResolvedValueOnce([
      { owner: "acme", name: "web", is_private: false, is_tracked: true },
    ]);
    const { wrapper } = await setup();
    await flushPromises();
    const input = wrapper.get('input[aria-label="Find a repository, or type owner/name"]');
    await input.setValue("vuejs/core");
    const track = wrapper.findAll("button").find((button) =>
      button.text().includes("Track vuejs/core"),
    );
    expect(track).toBeDefined();
    await track?.trigger("click");
    await flushPromises();
    expect(backendMock.trackRepository).toHaveBeenCalledWith(1, "vuejs", "core", true);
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

  it("says when nothing matches without standing empty heads above it", async () => {
    const { wrapper } = await setup();
    await flushPromises();
    expect(wrapper.text()).toContain(
      "Nothing matches. Type owner/name to track a repository that isn't in the list.",
    );
    expect(wrapper.find(".options__title").exists()).toBe(false);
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
});
