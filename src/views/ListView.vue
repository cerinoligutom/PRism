<script setup lang="ts">
import { computed } from "vue";

import type { PullRequestKey, Row } from "@/api/types";
import ListViewControls from "@/components/lists/ListViewControls.vue";
import ListEmpty, { type ListEmptyState } from "@/components/shell/ListEmpty.vue";
import ListPage from "@/components/shell/ListPage.vue";
import ListRows from "@/components/shell/ListRows.vue";
import PageWithPane from "@/components/shell/PageWithPane.vue";
import { useListViewRoute } from "@/composables/useListViewRoute";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import {
  useOpenRowPlacement,
  type OpenRowPin,
} from "@/composables/useOpenRowPlacement";
import { keyText, sameKey } from "@/lib/keys";
import { filterRows, groupRows, sortRows } from "@/lib/lists";
import { useAccountsStore } from "@/stores/accounts";
import { useAppearanceStore } from "@/stores/appearance";
import { useInboxStore } from "@/stores/inbox";
import { useSyncStore } from "@/stores/sync";

const {
  route,
  isViewRoute,
  isListRoute,
  view,
  viewMissing,
  list,
  pageTitle,
  queryValue,
  sortValue,
  groupValue,
  queryModel,
  onChipUpdate,
  onSort,
  onGroup,
  clearSearch,
} = useListViewRoute();
const inbox = useInboxStore();
const accounts = useAccountsStore();
const appearance = useAppearanceStore();
const sync = useSyncStore();
const now = useNowSeconds();
const { current } = useOpenPullRequest();

const rows = computed<readonly Row[]>(() => accounts.filterRows(inbox.rows));
const filteredSorted = computed<Row[]>(() => {
  const matched = filterRows(rows.value, {
    list: list.value,
    query: queryValue.value,
    now: now.value,
  });
  return sortRows(matched, sortValue.value);
});

const contextKey = computed(
  () =>
    `${route.path}\u0000${list.value}\u0000${queryValue.value}\u0000${sortValue.value}\u0000${groupValue.value}\u0000${accounts.selectedId ?? "all"}`,
);

function locate(source: readonly Row[], key: PullRequestKey) {
  const index = source.findIndex((row) => sameKey(row.key, key));
  if (index < 0) return null;
  const row = source[index];
  return row === undefined ? null : { row, location: index };
}

function findLive(key: PullRequestKey): Row | null {
  return rows.value.find((row) => sameKey(row.key, key)) ?? null;
}

function applyPin(
  source: readonly Row[],
  pin: OpenRowPin<number> | null,
  liveRow: Row | null,
): Row[] {
  if (pin === null) return source.slice();
  const without = source.filter((row) => !sameKey(row.key, pin.key));
  const pinnedRow = liveRow ?? pin.row;
  without.splice(Math.min(pin.location, without.length), 0, pinnedRow);
  return without;
}

const placement = useOpenRowPlacement<Row[], number>({
  current,
  contextKey,
  source: filteredSorted,
  locate,
  findLive,
  apply: applyPin,
});
const displayedRows = computed(() => placement.displayed.value);
const groups = computed(() => groupRows(displayedRows.value, groupValue.value));
const compact = computed(() => appearance.density === "compact");
const pageRows = computed<readonly Row[]>(() => displayedRows.value);
const openKey = computed(() => (current.value === null ? null : keyText(current.value.key)));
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


</script>

<template>
  <PageWithPane v-if="viewMissing" :rows="pageRows">
    <main class="list list--missing">
      <div class="list__missing">
        <h2 class="list__missing-title">This view doesn't exist any more.</h2>
      </div>
    </main>
  </PageWithPane>
  <template v-else>
    <ListPage
      :title="pageTitle"
      :summary="summaryText"
      v-model:search="queryModel"
      :rows="pageRows"
      :empty="emptyState !== null"
    >
      <template #toolbar>
        <ListViewControls
          :view="view"
          :list="list"
          :is-view="isViewRoute"
          :is-list="isListRoute"
          :query="queryValue"
          :sort="sortValue"
          :group="groupValue"
          @query="onChipUpdate"
          @sort="onSort"
          @group="onGroup"
        />
      </template>

      <template #empty>
        <ListEmpty
          v-if="emptyState !== null"
          :state="emptyState"
          @clear-search="clearSearch"
        />
      </template>

      <template v-if="groupValue === 'none'">
        <ListRows
          :rows="displayedRows"
          :now="now"
          :compact="compact"
          :open-key="openKey"
        />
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
          <ListRows
            :rows="group.rows"
            :now="now"
            :compact="compact"
            :open-key="openKey"
          />
        </section>
      </template>
    </ListPage>

  </template>
</template>

<style scoped>
.list--missing {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  background: var(--bg-1);
}

.list__missing {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 32px 20px;
  text-align: center;
}

.list__missing-title {
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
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

:root[data-density="compact"] .repo-group__head {
  height: 30px;
}
</style>
