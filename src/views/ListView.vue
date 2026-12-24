<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { toRaw } from "vue";
import { useRoute, useRouter } from "vue-router";

import type { Group, ListName, PullRequestKey, Row, Sort, View } from "@/api/types";
import InboxRow from "@/components/inbox/InboxRow.vue";
import FilterChips from "@/components/lists/FilterChips.vue";
import ViewNameDialog from "@/components/lists/ViewNameDialog.vue";
import ListBanners from "@/components/shell/ListBanners.vue";
import ListEmpty, { type ListEmptyState } from "@/components/shell/ListEmpty.vue";
import PageWithPane from "@/components/shell/PageWithPane.vue";
import SearchField from "@/components/shell/SearchField.vue";
import ViewOptionsPopover from "@/components/shell/ViewOptionsPopover.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismConfirmDialog from "@/components/ui/PRismConfirmDialog.vue";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { backend } from "@/api";
import { keyText, sameKey } from "@/lib/keys";
import {
  asListName,
  filterRows,
  GROUP_LABELS,
  groupRows,
  listName,
  SORT_LABELS,
  sortRows,
} from "@/lib/lists";
import { isSort } from "@/lib/query";
import { useAccountsStore } from "@/stores/accounts";
import { useAppearanceStore } from "@/stores/appearance";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";
import { useSyncStore } from "@/stores/sync";
import { useToastStore } from "@/stores/toast";

interface FlatPin {
  readonly key: PullRequestKey;
  readonly row: Row;
  readonly index: number;
}

const route = useRoute();
const router = useRouter();
const inbox = useInboxStore();
const accounts = useAccountsStore();
const appearance = useAppearanceStore();
const settings = useSettingsStore();
const sync = useSyncStore();
const toast = useToastStore();
const now = useNowSeconds();
const { current, open, close } = useOpenPullRequest();

const isViewRoute = computed(() => route.name === "view");
const isListRoute = computed(() => route.name === "list");

const view = computed<View | null>(() => {
  if (!isViewRoute.value) return null;
  const id = typeof route.params.id === "string" ? route.params.id : "";
  return settings.settings.views.find((item) => item.id === id) ?? null;
});
const viewMissing = computed(
  () => isViewRoute.value && settings.loaded && view.value === null,
);

const list = computed<ListName>(() => {
  if (isViewRoute.value) return view.value?.list ?? "all";
  const name = typeof route.params.name === "string" ? route.params.name : null;
  return asListName(name) ?? "all";
});

function queryText(value: unknown): string | null {
  if (typeof value === "string") return value;
  if (Array.isArray(value) && typeof value[0] === "string") return value[0];
  return null;
}

const queryValue = computed<string>(() => {
  const param = queryText(route.query.q);
  if (param !== null) return param;
  if (isViewRoute.value && view.value !== null) return view.value.query;
  return "";
});

const sortValue = computed<Sort>(() => {
  const param = queryText(route.query.sort);
  if (param !== null && isSort(param)) return param;
  if (isViewRoute.value && view.value !== null) return view.value.sort;
  return "updated";
});

const groupValue = computed<Group>(() => {
  const param = queryText(route.query.group);
  if (param === "none" || param === "repository") return param;
  if (isViewRoute.value && view.value !== null) return view.value.group;
  return "none";
});

const pageTitle = computed(() => {
  if (isViewRoute.value) return view.value?.name ?? "View";
  return listName(list.value);
});

const rows = computed<readonly Row[]>(() => accounts.filterRows(inbox.rows));
const filteredSorted = computed<Row[]>(() => {
  const matched = filterRows(rows.value, {
    list: list.value,
    query: queryValue.value,
    now: now.value,
  });
  return sortRows(matched, sortValue.value);
});

const queryModel = computed<string>({
  get: () => queryValue.value,
  set: (value) => {
    setRouteParams({ q: value }, "replace");
  },
});

const pin = ref<FlatPin | null>(null);

function cloneRow(row: Row): Row {
  return structuredClone(toRaw(row));
}

watch(
  [current, filteredSorted],
  () => {
    const active = current.value;
    if (active === null) {
      pin.value = null;
      return;
    }
    if (pin.value !== null && sameKey(pin.value.key, active.key)) {
      const live = rows.value.find((row) => sameKey(row.key, active.key));
      if (live !== undefined) pin.value = { ...pin.value, row: cloneRow(live) };
      return;
    }
    const index = filteredSorted.value.findIndex((row) => sameKey(row.key, active.key));
    if (index < 0) return;
    const row = filteredSorted.value[index];
    if (row === undefined) return;
    pin.value = { key: active.key, row: cloneRow(row), index };
  },
  { immediate: true },
);

const displayedRows = computed<Row[]>(() => {
  const base = filteredSorted.value.slice();
  const activePin = pin.value;
  if (activePin === null) return base;
  const without = base.filter((row) => !sameKey(row.key, activePin.key));
  const live = rows.value.find((row) => sameKey(row.key, activePin.key));
  const pinnedRow = live ?? activePin.row;
  const index = Math.min(activePin.index, without.length);
  without.splice(index, 0, pinnedRow);
  return without;
});

const groups = computed(() => groupRows(displayedRows.value, groupValue.value));

const summaryText = computed(
  () => `${displayedRows.value.length} ${displayedRows.value.length === 1 ? "pull request" : "pull requests"}`,
);

const emptyState = computed<ListEmptyState | null>(() => {
  if (displayedRows.value.length > 0) return null;
  if (rows.value.length === 0) {
    const loading = sync.statuses.find(
      (status) => status.last_synced_at === null && status.problem === null,
    );
    if (loading !== undefined) {
      const progress =
        sync.statuses.find((status) => status.progress !== null)?.progress ?? null;
      return { kind: "loading", progress };
    }
    return { kind: "none" };
  }
  if (queryValue.value.trim().length > 0) return { kind: "search" };
  return { kind: "none" };
});

const openKey = computed(() => (current.value === null ? null : keyText(current.value.key)));

const saveDialogOpen = ref(false);
const renameDialogOpen = ref(false);
const deleteDialogOpen = ref(false);

function setRouteParams(
  values: { q?: string; sort?: Sort; group?: Group },
  mode: "push" | "replace",
): void {
  const next: Record<string, string | string[]> = {};
  for (const [name, value] of Object.entries(route.query)) {
    if (name === "q" || name === "sort" || name === "group") continue;
    if (typeof value === "string") next[name] = value;
    else if (Array.isArray(value)) {
      next[name] = value.filter((item): item is string => typeof item === "string");
    }
  }
  next.q = values.q ?? queryValue.value;
  next.sort = values.sort ?? sortValue.value;
  next.group = values.group ?? groupValue.value;
  const location = { path: route.path, query: next, hash: route.hash };
  if (mode === "push") void router.push(location);
  else void router.replace(location);
}

function onChipUpdate(value: string): void {
  setRouteParams({ q: value }, "push");
}

function onSortChange(event: Event): void {
  const target = event.target;
  if (!(target instanceof HTMLSelectElement) || !isSort(target.value)) return;
  setRouteParams({ sort: target.value }, "push");
}

function onGroupChange(event: Event): void {
  const target = event.target;
  if (!(target instanceof HTMLSelectElement)) return;
  if (target.value !== "none" && target.value !== "repository") return;
  setRouteParams({ group: target.value }, "push");
}

function clearSearch(): void {
  setRouteParams({ q: "" }, "push");
}

function openRow(key: PullRequestKey): void {
  void open(key);
}

function openAsk(key: PullRequestKey, askKey: string): void {
  void open(key, askKey);
}

async function openGithub(url: string): Promise<void> {
  try {
    await backend.openUrl(url);
  } catch {
    toast.show("Couldn't open GitHub.", { variant: "danger" });
  }
}

async function archiveRow(key: PullRequestKey): Promise<void> {
  const activeKey = current.value?.key ?? null;
  const ok = await inbox.archive([key]);
  if (ok && activeKey !== null && sameKey(activeKey, key)) await close();
}

function makeViewId(): string {
  return `view-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;
}

async function saveAsView(name: string): Promise<void> {
  const entry: View = {
    id: makeViewId(),
    name,
    list: list.value,
    query: queryValue.value,
    group: groupValue.value,
    sort: sortValue.value,
  };
  const saved = await settings.save({
    views: [...settings.settings.views.map((item) => ({ ...item })), entry],
  });
  if (saved) toast.show("View saved", { variant: "success" });
}

async function updateView(
  changes: Partial<Pick<View, "name" | "query" | "sort" | "group">>,
): Promise<boolean> {
  const target = view.value;
  if (target === null) return false;
  const views = settings.settings.views.map((item) =>
    item.id === target.id ? { ...item, ...changes } : { ...item },
  );
  return await settings.save({ views });
}

async function renameView(name: string): Promise<void> {
  if (await updateView({ name })) toast.show("View renamed", { variant: "success" });
}

async function updateCurrentView(): Promise<void> {
  const saved = await updateView({
    query: queryValue.value,
    sort: sortValue.value,
    group: groupValue.value,
  });
  if (saved) toast.show("View updated", { variant: "success" });
}

async function deleteView(): Promise<void> {
  const target = view.value;
  if (target === null) return;
  deleteDialogOpen.value = false;
  const views = settings.settings.views
    .filter((item) => item.id !== target.id)
    .map((item) => ({ ...item }));
  const saved = await settings.save({ views });
  if (saved) await router.push(`/list/${target.list}`);
}
</script>

<template>
  <PageWithPane>
    <main class="list">
      <header class="list__head">
        <h1 class="list__title">{{ pageTitle }}</h1>
        <span class="list__summary">{{ summaryText }}</span>
        <div class="list__tools">
          <SearchField v-model="queryModel" />
          <ViewOptionsPopover :show-sections="false" />
        </div>
      </header>

      <ListBanners />

      <div class="list__toolbar">
        <FilterChips :query="queryValue" @update:query="onChipUpdate" />
        <div class="list__toolbar-right">
          <label class="list__control">
            <span class="list__control-label">Sort</span>
            <select
              class="input list__select"
              aria-label="Sort pull requests"
              :value="sortValue"
              @change="onSortChange"
            >
              <option v-for="(label, value) in SORT_LABELS" :key="value" :value="value">
                {{ label }}
              </option>
            </select>
          </label>
          <label class="list__control">
            <span class="list__control-label">Group</span>
            <select
              class="input list__select"
              aria-label="Group pull requests"
              :value="groupValue"
              @change="onGroupChange"
            >
              <option v-for="(label, value) in GROUP_LABELS" :key="value" :value="value">
                {{ label }}
              </option>
            </select>
          </label>
          <template v-if="isViewRoute && view !== null">
            <PRismButton size="sm" @click="renameDialogOpen = true">Rename</PRismButton>
            <PRismButton size="sm" @click="updateCurrentView">Update</PRismButton>
            <PRismButton size="sm" variant="danger" @click="deleteDialogOpen = true">
              Delete
            </PRismButton>
          </template>
          <PRismButton
            v-else-if="isListRoute"
            size="sm"
            @click="saveDialogOpen = true"
          >
            Save as view
          </PRismButton>
        </div>
      </div>

      <div v-if="viewMissing" class="list__empty">
        <div class="list__missing">
          <h2 class="list__missing-title">This view doesn't exist any more.</h2>
          <PRismButton to="/">Go to inbox</PRismButton>
        </div>
      </div>
      <div v-else-if="emptyState !== null" class="list__empty">
        <ListEmpty :state="emptyState" @clear-search="clearSearch" />
      </div>
      <div v-else class="list__scroll scroll">
        <template v-if="groupValue === 'none'">
          <ul class="list-rows">
            <li v-for="row in displayedRows" :key="keyText(row.key)">
              <InboxRow
                :row="row"
                :now="now"
                :compact="appearance.density === 'compact'"
                :open="openKey === keyText(row.key)"
                @open="openRow"
                @open-ask="openAsk"
                @open-github="openGithub"
                @archive="archiveRow"
              />
            </li>
          </ul>
        </template>
        <template v-else>
          <section
            v-for="(group, index) in groups"
            :key="group.key ?? index"
            class="repo-group"
            :aria-labelledby="`repo-group-${index}`"
          >
            <h2 :id="`repo-group-${index}`" class="repo-group__head">
              {{ group.label }}
              <span class="repo-group__count">{{ group.rows.length }}</span>
            </h2>
            <ul class="list-rows">
              <li v-for="row in group.rows" :key="keyText(row.key)">
                <InboxRow
                  :row="row"
                  :now="now"
                  :compact="appearance.density === 'compact'"
                  :open="openKey === keyText(row.key)"
                  @open="openRow"
                  @open-ask="openAsk"
                  @open-github="openGithub"
                  @archive="archiveRow"
                />
              </li>
            </ul>
          </section>
        </template>
      </div>
    </main>
  </PageWithPane>

  <ViewNameDialog
    v-model:open="saveDialogOpen"
    title="Save as view"
    confirm-label="Save"
    :initial-name="listName(list)"
    description="Give this view a name so you can find it again."
    @submit="saveAsView"
  />
  <ViewNameDialog
    v-model:open="renameDialogOpen"
    title="Rename view"
    confirm-label="Rename"
    :initial-name="view?.name ?? ''"
    description="Choose a new name for this view."
    @submit="renameView"
  />
  <PRismConfirmDialog
    v-model:open="deleteDialogOpen"
    title="Delete view?"
    confirm-label="Delete"
    variant="danger"
    @confirm="deleteView"
  >
    <template #description>
      Delete {{ view?.name ?? "this view" }}? Its search and order will be lost.
    </template>
  </PRismConfirmDialog>
</template>

<style scoped>
.list {
  --stat-columns: 92px 76px 62px 108px;
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  background: var(--bg-1);
  container: list / inline-size;
}

.list__head {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 52px;
  padding: 0 16px 0 20px;
  border-bottom: 1px solid var(--border-1);
  flex: none;
  min-width: 0;
}

.list__title {
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
  white-space: nowrap;
  flex: none;
}

.list__summary {
  color: var(--text-faint);
  font-size: var(--fs-11);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  min-width: 0;
  flex: 0 1 auto;
}

.list__tools {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 6px;
  flex: none;
  min-width: 0;
}

.list__toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 8px 16px 8px 20px;
  border-bottom: 1px solid var(--border-1);
  flex: none;
}

.list__toolbar-right {
  margin-left: auto;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.list__control {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.list__control-label {
  font-size: var(--fs-10);
  color: var(--text-faint);
}

.list__select {
  width: auto;
  height: 26px;
  padding: 0 8px;
  font-size: var(--fs-11);
}

.list__scroll {
  overflow: auto;
  flex: 1;
  min-height: 0;
  padding-bottom: 32px;
}

.list__empty {
  flex: 1;
  min-height: 0;
  display: flex;
}

.list__missing {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  padding: 32px 20px;
  text-align: center;
}

.list__missing-title {
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
}

.list-rows {
  list-style: none;
  margin: 0;
  padding: 0;
}

.repo-group__head {
  position: sticky;
  top: 0;
  z-index: 2;
  display: flex;
  align-items: center;
  gap: 7px;
  height: 34px;
  margin: 0;
  padding: 0 16px 0 12px;
  background: color-mix(in oklab, var(--bg-2) 94%, transparent);
  backdrop-filter: blur(8px);
  border-bottom: 1px solid var(--border-1);
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
}

.repo-group + .repo-group .repo-group__head {
  border-top: 1px solid var(--border-1);
  margin-top: -1px;
}

.repo-group__count {
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  font-weight: 500;
  line-height: 1;
  color: var(--text-faint);
}

@container list (width < 780px) {
  .list__summary {
    display: none;
  }

  .list__tools {
    flex: 1 1 auto;
  }
}

:root[data-density="compact"] .list {
  --stat-columns: 72px 76px 62px 168px;
}

:root[data-density="compact"] .repo-group__head {
  height: 30px;
}
</style>
