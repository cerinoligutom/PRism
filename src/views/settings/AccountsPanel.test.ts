import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";
import { WifiOff } from "@lucide/vue";

import type { Account, SignInTarget, SyncStatus } from "@/api/types";
import { useAccountsStore } from "@/stores/accounts";
import { useSyncStore } from "@/stores/sync";
import { useToastStore } from "@/stores/toast";
import AccountsPanel from "./AccountsPanel.vue";

const backendMock = vi.hoisted(() => ({
  listAccounts: vi.fn<() => Promise<Account[]>>(),
  renameAccount: vi.fn<(accountId: number, label: string) => Promise<Account>>(),
  removeAccount: vi.fn<(accountId: number) => Promise<void>>(),
  signIn: vi.fn<
    (target: SignInTarget, onPrompt: (prompt: { user_code: string; verification_uri: string }) => void) => Promise<Account>
  >(),
  cancelSignIn: vi.fn<() => Promise<void>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
  githubAccessUrl: vi.fn<() => Promise<string>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const ADA: Account = {
  id: 1,
  login: "ada",
  label: "Work",
  avatar_url: null,
  scopes: [],
};

function status(overrides: Partial<SyncStatus> = {}): SyncStatus {
  const now = Math.floor(Date.now() / 1000);
  return {
    account_id: 1,
    phase: "waiting",
    last_synced_at: now - 20,
    next_sync_at: now + 40,
    progress: null,
    problem: null,
    unreadable: [],
    budget: null,
    ...overrides,
  };
}

async function setup(statuses: SyncStatus[] = [status()]) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const accounts = useAccountsStore();
  accounts.accounts = [ADA];
  accounts.loaded = true;
  useSyncStore().statuses = statuses;
  const wrapper = mount(AccountsPanel, {
    global: { plugins: [pinia] },
    attachTo: document.body,
  });
  await flushPromises();
  return { wrapper, accounts };
}

describe("AccountsPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    backendMock.listAccounts.mockResolvedValue([ADA]);
    backendMock.cancelSignIn.mockResolvedValue(undefined);
    backendMock.openUrl.mockResolvedValue(undefined);
    backendMock.githubAccessUrl.mockResolvedValue(
      "https://github.com/settings/applications",
    );
    backendMock.signIn.mockImplementation(async (_target, onPrompt) => {
      onPrompt({ user_code: "WDJB-MJHT", verification_uri: "https://github.com/login/device" });
      return ADA;
    });
  });

  afterEach(() => {
    document.body.innerHTML = "";
  });

  it("renames with Enter and blur, ignores Escape and uses the login when empty", async () => {
    backendMock.renameAccount.mockImplementation(async (_id, label) => ({
      ...ADA,
      label: label.trim().length === 0 ? ADA.login : label.trim(),
    }));
    const { wrapper } = await setup();
    await wrapper.findAll("button").find((button) => button.text() === "Rename")?.trigger("click");
    await nextTick();
    const input = wrapper.get('input[aria-label="Account name for ada"]');
    expect(document.activeElement).toBe(input.element);
    await input.setValue("Private");
    await input.trigger("keydown", { key: "Enter" });
    await flushPromises();
    expect(backendMock.renameAccount).toHaveBeenCalledWith(1, "Private");
    expect(wrapper.text()).toContain("Private");
    expect(document.activeElement?.textContent?.trim()).toBe("Rename");

    await wrapper.findAll("button").find((button) => button.text() === "Rename")?.trigger("click");
    const second = wrapper.get('input[aria-label="Account name for ada"]');
    await second.setValue("Ignored");
    await second.trigger("keydown", { key: "Escape" });
    await flushPromises();
    expect(backendMock.renameAccount).toHaveBeenCalledTimes(1);
    expect(document.activeElement?.textContent?.trim()).toBe("Rename");

    await wrapper.findAll("button").find((button) => button.text() === "Rename")?.trigger("click");
    const third = wrapper.get('input[aria-label="Account name for ada"]');
    await third.setValue("");
    await third.trigger("blur");
    await flushPromises();
    expect(backendMock.renameAccount).toHaveBeenLastCalledWith(1, "");
    expect(wrapper.text()).toContain("ada");
  });

  it("makes Sign in again a default button only when signed out and opens the code dialog", async () => {
    let resolveSignIn: (account: Account) => void = () => undefined;
    backendMock.signIn.mockImplementation((_target, onPrompt) => {
      onPrompt({
        user_code: "WDJB-MJHT",
        verification_uri: "https://github.com/login/device",
      });
      return new Promise<Account>((resolve) => {
        resolveSignIn = resolve;
      });
    });
    const { wrapper } = await setup([status({ problem: "signed_out" })]);
    const signIn = wrapper.findAll("button").find((button) =>
      button.text().includes("Sign in again"),
    );
    expect(signIn?.classes()).not.toContain("btn-ghost");
    await signIn?.trigger("click");
    await flushPromises();
    expect(document.querySelector(".dialog__title")?.textContent).toBe("Sign in again as ada");
    expect(backendMock.signIn).toHaveBeenCalledWith(
      { kind: "existing", account_id: 1 },
      expect.any(Function),
    );
    expect(document.body.textContent).toContain("Enter this code on GitHub");
    expect(document.body.textContent).toContain("Copy the code and open GitHub");
    resolveSignIn(ADA);
    await flushPromises();
  });

  it("keeps the remove dialog open with the reason when removal fails", async () => {
    backendMock.removeAccount.mockRejectedValueOnce({ kind: "network" });
    const { wrapper, accounts } = await setup();
    await wrapper.findAll("button").find((button) => button.text() === "Remove")?.trigger("click");
    await flushPromises();
    const confirm = document.querySelectorAll<HTMLButtonElement>(".dialog__foot button");
    confirm[1]?.click();
    await flushPromises();
    expect(accounts.accounts).toHaveLength(1);
    expect(document.querySelector(".dialog")).not.toBeNull();
    expect(document.querySelector('[role="alert"]')?.textContent).toContain(
      "PRism couldn't reach GitHub. Check your connection and try again.",
    );
  });

  it("uses the sync problem table for an account's icon and tone", async () => {
    const { wrapper } = await setup([status({ problem: "offline" })]);
    const line = wrapper.get(".account__line");
    expect(line.classes()).toContain("account__line--warning");
    expect(wrapper.findComponent(WifiOff).exists()).toBe(true);
  });

  it("closes the add dialog with a toast when the account connects", async () => {
    const { wrapper, accounts } = await setup();
    const toast = useToastStore();
    await wrapper.findAll("button").find((button) =>
      button.text().includes("Add an account"),
    )?.trigger("click");
    await flushPromises();
    expect(document.body.textContent).toContain("Add an account");
    const continueButton = Array.from(document.querySelectorAll<HTMLButtonElement>("button")).find(
      (button) => button.textContent?.trim() === "Continue",
    );
    continueButton?.click();
    await flushPromises();
    expect(backendMock.signIn).toHaveBeenCalledWith(
      { kind: "new", label: "" },
      expect.any(Function),
    );
    expect(accounts.accounts).toEqual([ADA]);
    expect(toast.toasts.at(-1)?.message).toBe("ada is connected.");
    expect(document.querySelector(".dialog")).toBeNull();
  });

  it("submits the add form and starts signing in", async () => {
    let resolveSignIn: (account: Account) => void = () => undefined;
    backendMock.signIn.mockImplementation((_target, onPrompt) => {
      onPrompt({
        user_code: "WDJB-MJHT",
        verification_uri: "https://github.com/login/device",
      });
      return new Promise<Account>((resolve) => {
        resolveSignIn = resolve;
      });
    });
    const { wrapper } = await setup();
    await wrapper.findAll("button").find((button) =>
      button.text().includes("Add an account"),
    )?.trigger("click");
    await flushPromises();
    const form = document.querySelector("form");
    expect(form).not.toBeNull();
    const continueButton = Array.from(
      document.querySelectorAll<HTMLButtonElement>(".dialog__foot button"),
    ).find((button) => button.textContent?.trim() === "Continue");
    expect(continueButton?.getAttribute("type")).toBe("submit");
    expect(continueButton?.getAttribute("form")).toBe(form?.id);
    const input = document.querySelector<HTMLInputElement>(".dialog input");
    if (input === null) throw new Error("missing name field");
    input.value = "Work";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    await nextTick();
    form?.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
    await flushPromises();
    expect(backendMock.signIn).toHaveBeenCalledWith(
      { kind: "new", label: "Work" },
      expect.any(Function),
    );
    expect(document.querySelector(".dialog__title")?.textContent).toBe("Add an account");
    expect(document.body.textContent).toContain("Enter this code on GitHub");
    resolveSignIn(ADA);
    await flushPromises();
  });
});
