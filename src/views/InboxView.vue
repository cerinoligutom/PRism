<script setup lang="ts">
import { computed, ref } from "vue";

import type { PullRequestKey, Row, Section } from "@/api/types";
import InboxSection from "@/components/inbox/InboxSection.vue";
import ListEmpty, { type ListEmptyState } from "@/components/shell/ListEmpty.vue";
import ListPage from "@/components/shell/ListPage.vue";
import { useFoldedSections } from "@/composables/useFoldedSections";
import { loadingEmptyState } from "@/lib/emptyState";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import {
  useOpenRowPlacement,
  type OpenRowPin,
} from "@/composables/useOpenRowPlacement";
import { keyText, sameKey } from "@/lib/keys";
import { parseQuery } from "@/lib/query";
import { placeOf, putBack, type RowPlace } from "@/lib/rowPlace";
import {
  emptySectionsText,
  groupSections,
  summariseInbox,
  type SectionGroup,
} from "@/lib/sections";
import { useAccountsStore } from "@/stores/accounts";
import { useAppearanceStore } from "@/stores/appearance";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";
import { useSyncStore } from "@/stores/sync";

interface SectionLocation {
  readonly section: Section;
  readonly place: RowPlace;
}

const inbox = useInboxStore();
const accounts = useAccountsStore();
const settings = useSettingsStore();
const appearance = useAppearanceStore();
const sync = useSyncStore();
const { current } = useOpenPullRequest();
const { isFolded, toggle: toggleSection } = useFoldedSections();
const now = useNowSeconds();

const query = ref("");

const rows = computed<readonly Row[]>(() => accounts.filterRows(inbox.rows));
const searching = computed(() => query.value.trim().length > 0);
const filteredRows = computed<readonly Row[]>(() => {
  const matches = parseQuery(query.value, now.value);
  return rows.value.filter((row) => matches(row));
});
const liveGroups = computed<SectionGroup[]>(() =>
  groupSections(filteredRows.value, settings.settings.sections),
);
/** What the inbox shows without a search. The other rows are only in the lists on the left. */
const inboxRows = computed<readonly Row[]>(() =>
  rowsOf(groupSections(rows.value, settings.settings.sections)),
);
const inboxSummary = computed(() => summariseInbox(inboxRows.value));
const compact = computed(() => appearance.density === "compact");
/** A search shows what it finds, however old it is. */
const recentDays = computed(() => (searching.value ? 0 : settings.settings.recent_days));

const contextKey = computed(() => {
  const sections = settings.settings.sections
    .map((section) => `${section.section}:${section.visible ? "1" : "0"}`)
    .join(",");
  return `${query.value}\u0000${accounts.selectedId ?? "all"}\u0000${sections}\u0000${recentDays.value}`;
});

function rowsOf(groups: readonly SectionGroup[]): Row[] {
  return groups.flatMap((group) => group.rows);
}

function locate(
  groups: readonly SectionGroup[],
  key: PullRequestKey,
): { row: Row; location: SectionLocation } | null {
  for (const group of groups) {
    const index = group.rows.findIndex((row) => sameKey(row.key, key));
    if (index >= 0) {
      const row = group.rows[index];
      if (row !== undefined) {
        return { row, location: { section: group.section, place: placeOf(group.rows, index) } };
      }
    }
  }
  return null;
}

function findLive(key: PullRequestKey): Row | null {
  return rows.value.find((row) => sameKey(row.key, key)) ?? null;
}

function applyPin(
  groups: readonly SectionGroup[],
  pin: OpenRowPin<SectionLocation> | null,
  liveRow: Row | null,
): SectionGroup[] {
  if (pin === null) return groups.map((group) => ({ ...group, rows: group.rows.slice() }));
  if (!groups.some((group) => group.section === pin.location.section)) {
    return groups.map((group) => ({ ...group, rows: group.rows.slice() }));
  }
  return groups.map((group) => ({
    ...group,
    rows:
      group.section === pin.location.section
        ? putBack(group.rows, liveRow ?? pin.row, pin.location.place)
        : group.rows.filter((row) => !sameKey(row.key, pin.key)),
  }));
}

const placement = useOpenRowPlacement<SectionGroup[], SectionLocation>({
  current,
  contextKey,
  source: liveGroups,
  locate,
  findLive,
  apply: applyPin,
});

const displayedGroups = computed(() => placement.displayed.value);
const shownGroups = computed(() =>
  displayedGroups.value.filter((group) => group.rows.length > 0),
);
const emptySections = computed(() =>
  displayedGroups.value
    .filter((group) => group.rows.length === 0)
    .map((group) => group.section),
);
const emptyLine = computed(() => emptySectionsText(emptySections.value));
const friendly = computed(
  () => !searching.value && inboxSummary.value.needYou === 0 && shownGroups.value.length > 0,
);

const summaryText = computed<string>(() => {
  if (rows.value.length === 0) return "";
  if (searching.value) {
    return `${rowsOf(liveGroups.value).length} of ${inboxRows.value.length} match`;
  }
  return inboxSummary.value.text;
});

const emptyState = computed<ListEmptyState | null>(() => {
  if (shownGroups.value.length > 0) return null;
  if (rows.value.length === 0) {
    const loading = loadingEmptyState(sync.statuses, inbox.current);
    if (loading !== null) return loading;
    return { kind: "none", list: "inbox" };
  }
  if (searching.value) return { kind: "search", inLists: filteredRows.value.length };
  return { kind: "other-lists" };
});

const pageRows = computed<Row[]>(() => rowsOf(displayedGroups.value));

const openKey = computed(() => (current.value === null ? null : keyText(current.value.key)));

function clearSearch(): void {
  query.value = "";
  const input = document.querySelector<HTMLInputElement>("[data-search-input]");
  input?.focus();
}
</script>

<template>
  <ListPage
    title="Inbox"
    :summary="summaryText"
    v-model:search="query"
    :rows="pageRows"
    :show-sections="true"
    :empty="emptyState !== null"
    :context="contextKey"
  >
    <template #empty>
      <ListEmpty
        v-if="emptyState !== null"
        :state="emptyState"
        @clear-search="clearSearch"
      />
    </template>

    <p v-if="friendly" class="list__friendly">Nothing needs you right now</p>
    <InboxSection
      v-for="group in shownGroups"
      :key="group.section"
      :group="group"
      :folded="isFolded(group.section)"
      :recent-days="recentDays"
      :now="now"
      :compact="compact"
      :open-key="openKey"
      @toggle="toggleSection"
    />
    <p v-if="!searching && emptyLine.length > 0" class="empties">{{ emptyLine }}</p>
  </ListPage>
</template>

<style scoped>
.list__friendly {
  padding: 14px 20px;
  font-size: var(--fs-12);
  color: var(--text-mute);
  border-bottom: 1px solid var(--border-1);
}

.empties {
  padding: 16px 20px;
  font-size: var(--fs-11);
  color: var(--text-faint);
}
</style>
