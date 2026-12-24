<script setup lang="ts">
import { computed } from "vue";

import type { PullRequestKey, Row } from "@/api/types";
import ListViewControls from "@/components/lists/ListViewControls.vue";
import ListEmpty, { type EmptyList, type ListEmptyState } from "@/components/shell/ListEmpty.vue";
import ListGroup from "@/components/shell/ListGroup.vue";
import ListPage from "@/components/shell/ListPage.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismEmpty from "@/components/ui/PRismEmpty.vue";
import { useFoldedRepositories } from "@/composables/useFoldedSections";
import { useListViewRoute } from "@/composables/useListViewRoute";
import { loadingEmptyState } from "@/lib/emptyState";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import {
  useOpenRowPlacement,
  type OpenRowPin,
} from "@/composables/useOpenRowPlacement";
import { keyText, sameKey } from "@/lib/keys";
import { filterRows, groupRows, sortRows } from "@/lib/lists";
import { placeOf, putBack, type RowPlace } from "@/lib/rowPlace";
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
const { isFolded, toggle: toggleRepository } = useFoldedRepositories();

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
  return row === undefined ? null : { row, location: placeOf(source, index) };
}

function findLive(key: PullRequestKey): Row | null {
  return rows.value.find((row) => sameKey(row.key, key)) ?? null;
}

function applyPin(
  source: readonly Row[],
  pin: OpenRowPin<RowPlace> | null,
  liveRow: Row | null,
): Row[] {
  return pin === null ? source.slice() : putBack(source, liveRow ?? pin.row, pin.location);
}

const placement = useOpenRowPlacement<Row[], RowPlace>({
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
const pageSummary = computed(() => (groupValue.value === "none" ? "" : summaryText.value));

function onGroupToggle(key: string | null): void {
  if (key !== null) toggleRepository(key);
}

const emptyList = computed<EmptyList>(() =>
  isViewRoute.value && view.value !== null ? "view" : list.value,
);
const hasCustomQuery = computed(() => {
  if (queryValue.value.trim().length === 0) return false;
  const viewQuery = isViewRoute.value ? (view.value?.query ?? "") : "";
  return queryValue.value !== viewQuery;
});

const emptyState = computed<ListEmptyState | null>(() => {
  if (displayedRows.value.length > 0) return null;
  if (rows.value.length === 0) {
    const loading = loadingEmptyState(sync.statuses, inbox.current);
    if (loading !== null) return loading;
    return { kind: "none", list: emptyList.value };
  }
  if (hasCustomQuery.value) return { kind: "search" };
  return { kind: "none", list: emptyList.value };
});
</script>

<template>
  <ListPage v-if="viewMissing" :title="pageTitle" :rows="pageRows" empty>
    <template #actions><span></span></template>
    <template #empty>
      <PRismEmpty title="This view doesn't exist any more">
        <PRismButton to="/">Go to the inbox</PRismButton>
      </PRismEmpty>
    </template>
  </ListPage>
  <template v-else>
    <ListPage
      :title="pageTitle"
      :summary="pageSummary"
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
        <ListGroup
          :rows="displayedRows"
          :now="now"
          :compact="compact"
          :open-key="openKey"
        />
      </template>
      <template v-else>
        <ListGroup
          v-for="(group, index) in groups"
          :key="group.key ?? index"
          :rows="group.rows"
          :now="now"
          :compact="compact"
          :open-key="openKey"
          :title="group.label ?? undefined"
          :folded="group.key !== null ? isFolded(group.key) : undefined"
          @toggle="onGroupToggle(group.key)"
        />
      </template>
    </ListPage>

  </template>
</template>
