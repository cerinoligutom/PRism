<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted } from "vue";
import { useRoute, useRouter } from "vue-router";

import type { Row } from "@/api/types";
import ListEmpty, { type ListEmptyState } from "@/components/shell/ListEmpty.vue";
import ListPage from "@/components/shell/ListPage.vue";
import ListRows from "@/components/shell/ListRows.vue";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { keyText } from "@/lib/keys";
import { parseQuery } from "@/lib/query";
import { useAccountsStore } from "@/stores/accounts";
import { useAppearanceStore } from "@/stores/appearance";
import { useArchiveStore } from "@/stores/archive";
import { useSettingsStore } from "@/stores/settings";

const route = useRoute();
const router = useRouter();
const archive = useArchiveStore();
const accounts = useAccountsStore();
const appearance = useAppearanceStore();
const settings = useSettingsStore();
const now = useNowSeconds();
const { current } = useOpenPullRequest();

function queryText(value: unknown): string | null {
  if (typeof value === "string") return value;
  if (Array.isArray(value) && typeof value[0] === "string") return value[0];
  return null;
}

const queryValue = computed(() => queryText(route.query.q) ?? "");

function setSearch(value: string, mode: "push" | "replace"): void {
  const next: Record<string, string | string[]> = {};
  for (const [name, entry] of Object.entries(route.query)) {
    if (name === "q") continue;
    if (typeof entry === "string") next[name] = entry;
    else if (Array.isArray(entry)) {
      next[name] = entry.filter((item): item is string => typeof item === "string");
    }
  }
  next.q = value;
  const location = { path: route.path, query: next, hash: route.hash };
  if (mode === "push") void router.push(location);
  else void router.replace(location);
}

const queryModel = computed<string>({
  get: () => queryValue.value,
  set: (value) => setSearch(value, "replace"),
});

const baseRows = computed<readonly Row[]>(() => accounts.filterRows(archive.sortedRows));
const displayedRows = computed<readonly Row[]>(() => {
  const matches = parseQuery(queryValue.value, now.value);
  return baseRows.value.filter((row) => matches(row));
});
const compact = computed(() => appearance.density === "compact");
const openKey = computed(() => (current.value === null ? null : keyText(current.value.key)));
const summaryText = computed(() => {
  if (baseRows.value.length === 0) return "";
  return `${displayedRows.value.length} ${displayedRows.value.length === 1 ? "pull request" : "pull requests"}`;
});

const emptyState = computed<ListEmptyState | null>(() => {
  if (!archive.loaded) return null;
  if (baseRows.value.length === 0) {
    return { kind: "archive", afterDays: settings.settings.archive_after_days };
  }
  if (displayedRows.value.length === 0 && queryValue.value.trim().length > 0) {
    return { kind: "search" };
  }
  return null;
});

function clearSearch(): void {
  setSearch("", "push");
  const input = document.querySelector<HTMLInputElement>("[data-search-input]");
  input?.focus();
}

onMounted(() => {
  archive.start();
});

onBeforeUnmount(() => {
  archive.stop();
});
</script>

<template>
  <ListPage
    title="Archive"
    :summary="summaryText"
    v-model:search="queryModel"
    :rows="baseRows"
    :empty="emptyState !== null"
  >
    <template #empty>
      <ListEmpty
        v-if="emptyState !== null"
        :state="emptyState"
        @clear-search="clearSearch"
      />
    </template>
    <ListRows
      :rows="displayedRows"
      :now="now"
      :compact="compact"
      :open-key="openKey"
      archived
    />
  </ListPage>
</template>
