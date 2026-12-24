import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";
import { BuildingComplex, WifiOff } from "@lucide/vue";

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

const BEN: Account = {
  id: 2,
  login: "ben",
  label: "Personal",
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

async function setup(statuses: SyncStatus[] = [status()], accounts: Account[] = [ADA]) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const accountsStore = useAccountsStore();
  accountsStore.accounts = accounts;
  accountsStore.loaded = true;
  useSyncStore().statuses = statuses;
  const wrapper = mount(AccountsPanel, {
    global: { plugins: [pinia] },
    attachTo: document.body,
  });
  await flushPromises();
  return { wrapper, accounts: accountsStore };
}

function footerButtons(): HTMLButtonElement[] {
  return Array.from(document.querySelectorAll<HTMLButtonElement>(".dialog__foot button"));
}

function buttonWithText(text: string): HTMLButtonElement | undefined {
  return Array.from(document.querySelectorAll<HTMLButtonElement>("button")).find(
    (button) => button.textContent?.trim() === text,
  );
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

  it("says which GitHub login is behind an account with a name of its own", async () => {
    const unnamed: Account = { ...BEN, label: "ben" };
    const { wrapper } = await setup([status()], [ADA, unnamed]);
    expect(wrapper.findAll(".account-line__name").map((name) => name.text())).toEqual([
      "Work ada",
      "ben",
    ]);
  });

  it("renames in the shared name dialog and allows an empty name", async () => {
    backendMock.renameAccount.mockImplementation(async (_id, label) => ({
      ...ADA,
      label: label.trim().length === 0 ? ADA.login : label.trim(),
    }));
    const { wrapper } = await setup();
    buttonWithText("Rename")?.click();
    await flushPromises();
    expect(document.querySelector(".dialog__title")?.textContent).toBe("Rename account");
    expect(document.body.textContent).toContain("Without a name PRism shows the login");
    const input = document.querySelector<HTMLInputElement>(".dialog input");
    if (input === null) throw new Error("missing name field");
    expect(document.activeElement).toBe(input);
    expect(input.value).toBe("Work");
    expect(input.selectionStart).toBe(0);
    expect(input.selectionEnd).toBe("Work".length);
    input.value = "Private";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    await nextTick();
    footerButtons()[1]?.click();
    await flushPromises();
    expect(backendMock.renameAccount).toHaveBeenCalledWith(1, "Private");
    expect(wrapper.text()).toContain("Private");

    buttonWithText("Rename")?.click();
    await flushPromises();
    const second = document.querySelector<HTMLInputElement>(".dialog input");
    if (second === null) throw new Error("missing name field");
    second.value = "";
    second.dispatchEvent(new Event("input", { bubbles: true }));
    await nextTick();
    footerButtons()[1]?.click();
    await flushPromises();
    expect(backendMock.renameAccount).toHaveBeenLastCalledWith(1, "");
    expect(wrapper.text()).toContain("ada");

    buttonWithText("Rename")?.click();
    await flushPromises();
    const third = document.querySelector<HTMLInputElement>(".dialog input");
    if (third === null) throw new Error("missing name field");
    third.value = "Ignored";
    third.dispatchEvent(new Event("input", { bubbles: true }));
    await nextTick();
    footerButtons()[0]?.click();
    await flushPromises();
    expect(backendMock.renameAccount).toHaveBeenCalledTimes(2);
  });

  it("keeps the sidebar hint only with two or more accounts", async () => {
    const one = await setup();
    expect(one.wrapper.text()).toContain(
      "PRism shows the pull requests of all of them together.",
    );
    expect(one.wrapper.text()).not.toContain("Pick one in the sidebar");
    one.wrapper.unmount();

    const two = await setup([status(), status({ account_id: 2 })], [ADA, BEN]);
    expect(two.wrapper.text()).toContain(
      "PRism shows the pull requests of all of them together. Pick one in the sidebar to see only its own.",
    );
  });

  it("makes Sign in again a default button only when signed out and opens the code dialog with Cancel", async () => {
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
    expect(footerButtons().map((button) => button.textContent?.trim())).toEqual(["Cancel"]);
    resolveSignIn(ADA);
    await flushPromises();
  });

  it("shows Cancel and a focused primary Try again in the sign-in dialog after a failure", async () => {
    backendMock.signIn.mockRejectedValueOnce({ kind: "network" });
    await setup([status({ problem: "signed_out" })]);
    buttonWithText("Sign in again")?.click();
    await flushPromises();
    const buttons = footerButtons();
    expect(buttons.map((button) => button.textContent?.trim())).toEqual([
      "Cancel",
      "Try again",
    ]);
    expect(buttons[1]?.classList.contains("btn-primary")).toBe(true);
    expect(document.activeElement?.textContent?.trim()).toBe("Try again");
    const pending = new Promise<Account>(() => undefined);
    backendMock.signIn.mockReturnValueOnce(pending);
    buttons[1]?.click();
    await flushPromises();
    expect(backendMock.signIn).toHaveBeenCalledTimes(2);
  });

  it("goes to the link of the page once an account is gone", async () => {
    backendMock.removeAccount.mockResolvedValue(undefined);
    const link = document.createElement("a");
    link.href = "/settings/accounts";
    link.setAttribute("aria-current", "page");
    document.body.prepend(link);
    const { accounts } = await setup([status()], [ADA, BEN]);
    buttonWithText("Remove")?.focus();
    buttonWithText("Remove")?.click();
    await flushPromises();
    footerButtons()[1]?.click();
    await flushPromises();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(accounts.accounts.map((account) => account.login)).toEqual(["ben"]);
    expect(document.activeElement).toBe(link);
  });

  it("keeps the remove dialog open with the reason when removal fails", async () => {
    backendMock.removeAccount.mockRejectedValueOnce({ kind: "network" });
    const { wrapper, accounts } = await setup();
    await wrapper.findAll("button").find((button) => button.text() === "Remove")?.trigger("click");
    await flushPromises();
    const confirm = Array.from(document.querySelectorAll<HTMLButtonElement>(".dialog__foot button"));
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
    const line = wrapper.get(".account-line__line");
    expect(line.classes()).toContain("account-line__line--warning");
    expect(wrapper.findComponent(WifiOff).exists()).toBe(true);
  });

  it("names the organisation row without the external-link icon", async () => {
    const { wrapper } = await setup();
    const row = wrapper.findAll(".option").find((option) =>
      option.text().includes("Organisations can hide pull requests"),
    );
    expect(row).toBeDefined();
    expect(wrapper.findComponent(BuildingComplex).exists()).toBe(true);
    expect(wrapper.text()).not.toContain("Organisations can hide their pull requests from PRism");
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
    expect(toast.toasts.at(-1)?.message).toBe("ada is connected");
    expect(document.querySelector(".dialog")).toBeNull();
  });

  it("submits the add form and starts signing in with Cancel in the dialog footer", async () => {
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
    expect(footerButtons().map((button) => button.textContent?.trim())).toEqual(["Cancel"]);
    resolveSignIn(ADA);
    await flushPromises();
  });

  it("shows a primary Try again in the add dialog footer after a failed sign-in", async () => {
    backendMock.signIn.mockRejectedValueOnce({ kind: "code_expired" });
    const { wrapper } = await setup();
    await wrapper.findAll("button").find((button) =>
      button.text().includes("Add an account"),
    )?.trigger("click");
    await flushPromises();
    const form = document.querySelector("form");
    form?.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
    await flushPromises();
    const buttons = footerButtons();
    expect(buttons.map((button) => button.textContent?.trim())).toEqual([
      "Cancel",
      "Try again",
    ]);
    expect(buttons[1]?.classList.contains("btn-primary")).toBe(true);
    expect(document.activeElement?.textContent?.trim()).toBe("Try again");
  });
});
