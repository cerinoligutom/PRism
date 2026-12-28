import { defineStore } from "pinia";
import { computed, ref } from "vue";

import { backend } from "@/api";
import type { Account, Row, SignInPrompt, SignInTarget } from "@/api/types";
import { useToastStore } from "@/stores/toast";

const STORAGE_KEY = "prism:accounts:selected";

function readSelected(): number | null {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw === null) return null;
    const value = Number(raw);
    return Number.isInteger(value) && value > 0 ? value : null;
  } catch {
    return null;
  }
}

function writeSelected(id: number | null): void {
  try {
    if (id === null) window.localStorage.removeItem(STORAGE_KEY);
    else window.localStorage.setItem(STORAGE_KEY, String(id));
  } catch {
    // Storage may be off; the choice still holds for this session.
  }
}

export const useAccountsStore = defineStore("accounts", () => {
  const accounts = ref<Account[]>([]);
  const selectedId = ref<number | null>(readSelected());
  const loaded = ref(false);
  const toast = useToastStore();
  let attempted = false;
  let loading: Promise<boolean> | null = null;

  const selectedAccount = computed<Account | null>(
    () => accounts.value.find((account) => account.id === selectedId.value) ?? null,
  );

  function applyAccounts(listed: Account[]): void {
    accounts.value = listed;
    loaded.value = true;
    if (
      selectedId.value !== null &&
      !listed.some((account) => account.id === selectedId.value)
    ) {
      selectedId.value = null;
      writeSelected(null);
    }
  }

  async function load(): Promise<boolean> {
    try {
      applyAccounts(await backend.listAccounts());
      return true;
    } catch {
      toast.show("Couldn't load your accounts.", { variant: "danger" });
      return false;
    }
  }

  /** Load once for startup and route guards; later signs-in call `load` again. */
  async function ensureLoaded(): Promise<boolean> {
    if (loaded.value) return true;
    if (loading !== null) return loading;
    if (attempted) return false;
    attempted = true;
    loading = load().finally(() => {
      loading = null;
    });
    const result = await loading;
    if (result) attempted = false;
    return result;
  }

  function select(id: number | null): void {
    if (id !== null && !accounts.value.some((account) => account.id === id)) return;
    selectedId.value = id;
    writeSelected(id);
  }

  async function signIn(
    target: SignInTarget,
    onPrompt: (prompt: SignInPrompt) => void,
  ): Promise<Account> {
    const account = await backend.signIn(target, onPrompt);
    const refreshed = await load();
    if (!refreshed) {
      applyAccounts([
        ...accounts.value.filter((item) => item.id !== account.id),
        account,
      ]);
    }
    return account;
  }

  async function cancelSignIn(): Promise<void> {
    try {
      await backend.cancelSignIn();
    } catch {
      // A sign-in that already finished has nothing left to cancel.
    }
  }

  async function renameAccount(
    accountId: number,
    label: string,
  ): Promise<Account | null> {
    try {
      const updated = await backend.renameAccount(accountId, label);
      accounts.value = accounts.value.map((account) =>
        account.id === accountId ? updated : account,
      );
      return updated;
    } catch {
      toast.show("Couldn't rename the account.", { variant: "danger" });
      return null;
    }
  }

  async function removeAccount(
    accountId: number,
  ): Promise<{ ok: true } | { ok: false; error: unknown }> {
    try {
      await backend.removeAccount(accountId);
      accounts.value = accounts.value.filter((account) => account.id !== accountId);
      if (selectedId.value === accountId) select(null);
      return { ok: true };
    } catch (error) {
      return { ok: false, error };
    }
  }

  /** All accounts leaves out duplicates; one account shows all of its own rows. */
  function filterRows(rows: readonly Row[]): Row[] {
    if (selectedId.value === null) {
      return rows.filter((row) => !row.is_duplicate);
    }
    return rows.filter((row) => row.key.account_id === selectedId.value);
  }

  return {
    accounts,
    selectedId,
    selectedAccount,
    loaded,
    load,
    ensureLoaded,
    select,
    signIn,
    cancelSignIn,
    renameAccount,
    removeAccount,
    filterRows,
  };
});
