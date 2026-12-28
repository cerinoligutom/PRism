import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, SignInTarget } from "@/api/types";
import { useAccountsStore } from "./accounts";
import { useToastStore } from "./toast";

const backendMock = vi.hoisted(() => ({
  listAccounts: vi.fn<() => Promise<Account[]>>(),
  signIn: vi.fn<
    (target: SignInTarget, onPrompt: () => void) => Promise<Account>
  >(),
  cancelSignIn: vi.fn<() => Promise<void>>(),
  renameAccount: vi.fn<(accountId: number, label: string) => Promise<Account>>(),
  removeAccount: vi.fn<(accountId: number) => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const ADA: Account = {
  id: 1,
  login: "ada",
  label: "Work",
  avatar_url: null,
  scopes: [],
};

describe("accounts actions", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.clearAllMocks();
    window.localStorage.clear();
    backendMock.listAccounts.mockResolvedValue([ADA]);
    backendMock.cancelSignIn.mockResolvedValue(undefined);
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("chooses an account when the browser blocks storage", async () => {
    vi.spyOn(window, "localStorage", "get").mockImplementation(() => {
      throw new DOMException("Storage is blocked", "SecurityError");
    });
    const store = useAccountsStore();
    await store.load();
    store.select(1);
    expect(store.selectedId).toBe(1);
    store.select(null);
    expect(store.selectedId).toBeNull();
  });

  it("keeps loaded false and shows a toast when accounts cannot be loaded", async () => {
    backendMock.listAccounts.mockRejectedValueOnce(new Error("offline"));
    const store = useAccountsStore();
    const toast = useToastStore();
    expect(await store.ensureLoaded()).toBe(false);
    expect(store.loaded).toBe(false);
    expect(toast.toasts[0]?.message).toBe("Couldn't load your accounts.");
    expect(toast.toasts[0]?.variant).toBe("danger");
    expect(backendMock.listAccounts).toHaveBeenCalledOnce();
    expect(await store.ensureLoaded()).toBe(false);
    expect(backendMock.listAccounts).toHaveBeenCalledOnce();
  });

  it("signs in, loads accounts again and cancels through the backend", async () => {
    const store = useAccountsStore();
    backendMock.signIn.mockImplementation(async (_target, onPrompt) => {
      onPrompt();
      return ADA;
    });
    const account = await store.signIn({ kind: "new", label: "Work" }, () => undefined);
    expect(account).toEqual(ADA);
    expect(backendMock.listAccounts).toHaveBeenCalledOnce();
    expect(store.accounts).toEqual([ADA]);
    await store.cancelSignIn();
    expect(backendMock.cancelSignIn).toHaveBeenCalledOnce();
  });

  it("renames and removes accounts, keeping the account on failure", async () => {
    const store = useAccountsStore();
    const toast = useToastStore();
    await store.load();
    backendMock.renameAccount.mockResolvedValueOnce({ ...ADA, label: "Private" });
    expect((await store.renameAccount(1, "Private"))?.label).toBe("Private");
    expect(store.accounts[0]?.label).toBe("Private");

    backendMock.renameAccount.mockRejectedValueOnce(new Error("no"));
    expect(await store.renameAccount(1, "Other")).toBeNull();
    expect(toast.toasts.at(-1)?.message).toBe("Couldn't rename the account.");
    expect(toast.toasts.at(-1)?.variant).toBe("danger");

    backendMock.removeAccount.mockRejectedValueOnce({ kind: "not_found" });
    const failed = await store.removeAccount(1);
    expect(failed).toEqual({ ok: false, error: { kind: "not_found" } });
    expect(store.accounts).toHaveLength(1);

    backendMock.removeAccount.mockResolvedValueOnce(undefined);
    expect(await store.removeAccount(1)).toEqual({ ok: true });
    expect(store.accounts).toEqual([]);
  });
});
