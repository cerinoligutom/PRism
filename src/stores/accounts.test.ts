import { setActivePinia, createPinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, Row } from "@/api/types";
import { makeTestRow } from "@/lib/testFixtures";

const backendMock = vi.hoisted(() => ({
  listAccounts: vi.fn<() => Promise<Account[]>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useAccountsStore } from "./accounts";

const ACCOUNTS: Account[] = [
  { id: 1, login: "ada", label: "Personal", avatar_url: null, scopes: [] },
  { id: 2, login: "ben-okafor", label: "Work", avatar_url: null, scopes: [] },
];

const STORAGE_KEY = "prism:accounts:selected";

function row(accountId: number, id: string, isDuplicate = false): Row {
  return makeTestRow({
    key: { account_id: accountId, id },
    is_duplicate: isDuplicate,
  });
}

describe("accounts store", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    window.localStorage.clear();
    vi.clearAllMocks();
    backendMock.listAccounts.mockResolvedValue(ACCOUNTS);
  });

  it("loads accounts and starts with all accounts", async () => {
    const store = useAccountsStore();
    expect(store.selectedId).toBeNull();
    await store.load();
    expect(store.accounts).toEqual(ACCOUNTS);
    expect(store.loaded).toBe(true);
    expect(store.selectedAccount).toBeNull();
  });

  it("remembers the selected account in localStorage", async () => {
    const store = useAccountsStore();
    await store.load();
    store.select(2);
    expect(store.selectedId).toBe(2);
    expect(window.localStorage.getItem(STORAGE_KEY)).toBe("2");
    expect(store.selectedAccount?.login).toBe("ben-okafor");

    setActivePinia(createPinia());
    const reloaded = useAccountsStore();
    expect(reloaded.selectedId).toBe(2);
    await reloaded.load();
    expect(reloaded.selectedAccount?.id).toBe(2);

    reloaded.select(null);
    expect(reloaded.selectedId).toBeNull();
    expect(window.localStorage.getItem(STORAGE_KEY)).toBeNull();
  });

  it("ignores unknown accounts and drops a stale stored selection", async () => {
    window.localStorage.setItem(STORAGE_KEY, "99");
    const store = useAccountsStore();
    expect(store.selectedId).toBe(99);
    await store.load();
    expect(store.selectedId).toBeNull();
    expect(window.localStorage.getItem(STORAGE_KEY)).toBeNull();

    store.select(42);
    expect(store.selectedId).toBeNull();
  });

  it("leaves duplicates out for all accounts and shows every row for one", async () => {
    const store = useAccountsStore();
    await store.load();
    const rows = [
      row(1, "shared"),
      row(2, "shared", true),
      row(2, "only-work"),
      row(1, "only-personal"),
    ];
    expect(store.filterRows(rows).map((item) => `${item.key.account_id}:${item.key.id}`)).toEqual([
      "1:shared",
      "2:only-work",
      "1:only-personal",
    ]);
    store.select(2);
    expect(store.filterRows(rows).map((item) => item.key.id)).toEqual([
      "shared",
      "only-work",
    ]);
    store.select(1);
    expect(store.filterRows(rows).map((item) => item.key.id)).toEqual([
      "shared",
      "only-personal",
    ]);
  });
});
