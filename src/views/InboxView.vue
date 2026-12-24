<script setup lang="ts">
import { computed, ref } from "vue";

import type { PullRequestKey, Row, Section } from "@/api/types";
import InboxSection from "@/components/inbox/InboxSection.vue";
import ListEmpty, { type ListEmptyState } from "@/components/shell/ListEmpty.vue";
import ListPage from "@/components/shell/ListPage.vue";
import { useFoldedSections } from "@/composables/useFoldedSections";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import {
  useOpenRowPlacement,
  type OpenRowPin,
} from "@/composables/useOpenRowPlacement";
import { keyText, sameKey } from "@/lib/keys";
import { parseQuery } from "@/lib/query";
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
  readonly index: number;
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
const inboxSummary = computed(() => summariseInbox(rows.value));
const compact = computed(() => appearance.density === "compact");
const recentDays = computed(() => settings.settings.recent_days);

const contextKey = computed(() => {
  const sections = settings.settings.sections
    .map((section) => `${section.section}:${section.visible ? "1" : "0"}`)
    .join(",");
  return `${query.value}\u0000${accounts.selectedId ?? "all"}\u0000${sections}\u0000${recentDays.value}`;
});

function locate(
  groups: readonly SectionGroup[],
  key: PullRequestKey,
): { row: Row; location: SectionLocation } | null {
  for (const group of groups) {
    const index = group.rows.findIndex((row) => sameKey(row.key, key));
    if (index >= 0) {
      const row = group.rows[index];
      if (row !== undefined) return { row, location: { section: group.section, index } };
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
  const cleaned = groups.map((group) => ({
    ...group,
    rows: group.rows.filter((row) => !sameKey(row.key, pin.key)),
  }));
  const pinnedRow = liveRow ?? pin.row;
  return cleaned.map((group) => {
    if (group.section !== pin.location.section) return group;
    const nextRows = group.rows.slice();
    nextRows.splice(Math.min(pin.location.index, nextRows.length), 0, pinnedRow);
    return { ...group, rows: nextRows };
  });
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
    return `${filteredRows.value.length} of ${rows.value.length} match`;
  }
  return inboxSummary.value.text;
});

const emptyState = computed<ListEmptyState | null>(() => {
  if (shownGroups.value.length > 0) return null;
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
  if (searching.value && filteredRows.value.length === 0) return { kind: "search" };
  return { kind: "other-lists" };
});

const pageRows = computed<Row[]>(() =>
  displayedGroups.value.flatMap((group) => group.rows.slice()),
);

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
  >
    <template #empty>
      <ListEmpty
        v-if="emptyState !== null"
        :state="emptyState"
        @clear-search="clearSearch"
      />
    </template>

    <p v-if="friendly" class="list__friendly">Nothing needs you right now.</p>
    <InboxSection
      v-for="(group, index) in shownGroups"
      :key="group.section"
      :group="group"
      :show-columns="index === 0"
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
