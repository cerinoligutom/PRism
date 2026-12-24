import { defineStore } from "pinia";
import { computed, ref } from "vue";

import { backend } from "@/api";
import type { Account, Row } from "@/api/types";

const STORAGE_KEY = "prism:accounts:selected";

function readSelected(): number | null {
  if (typeof window === "undefined") return null;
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
  if (typeof window === "undefined") return;
  if (id === null) window.localStorage.removeItem(STORAGE_KEY);
  else window.localStorage.setItem(STORAGE_KEY, String(id));
}

export const useAccountsStore = defineStore("accounts", () => {
  const accounts = ref<Account[]>([]);
  const selectedId = ref<number | null>(readSelected());
  const loaded = ref(false);

  const selectedAccount = computed<Account | null>(
    () => accounts.value.find((account) => account.id === selectedId.value) ?? null,
  );

  async function load(): Promise<void> {
    const listed = await backend.listAccounts();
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

  function select(id: number | null): void {
    if (id !== null && !accounts.value.some((account) => account.id === id)) return;
    selectedId.value = id;
    writeSelected(id);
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
    select,
    filterRows,
  };
});
