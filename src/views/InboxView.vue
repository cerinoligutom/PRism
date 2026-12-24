<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { toRaw } from "vue";

import type { PullRequestKey, Row, Section } from "@/api/types";
import InboxSection from "@/components/inbox/InboxSection.vue";
import ListBanners from "@/components/shell/ListBanners.vue";
import ListEmpty, { type ListEmptyState } from "@/components/shell/ListEmpty.vue";
import PageWithPane from "@/components/shell/PageWithPane.vue";
import SearchField from "@/components/shell/SearchField.vue";
import ViewOptionsPopover from "@/components/shell/ViewOptionsPopover.vue";
import { useFoldedSections } from "@/composables/useFoldedSections";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { keyText, sameKey } from "@/lib/keys";
import { parseQuery } from "@/lib/query";
import {
  emptySectionsText,
  groupSections,
  summariseInbox,
  type SectionGroup,
} from "@/lib/sections";
import { backend } from "@/api";
import { useAccountsStore } from "@/stores/accounts";
import { useAppearanceStore } from "@/stores/appearance";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";
import { useSyncStore } from "@/stores/sync";
import { useToastStore } from "@/stores/toast";

interface Pin {
  readonly key: PullRequestKey;
  readonly row: Row;
  readonly section: Section;
  readonly index: number;
}

const inbox = useInboxStore();
const accounts = useAccountsStore();
const settings = useSettingsStore();
const appearance = useAppearanceStore();
const sync = useSyncStore();
const toast = useToastStore();
const { current, open, close } = useOpenPullRequest();
const { isFolded, toggle: toggleSection } = useFoldedSections();
const now = useNowSeconds();

const query = ref("");
const searchRef = ref<InstanceType<typeof SearchField> | null>(null);
const pin = ref<Pin | null>(null);

const rows = computed<readonly Row[]>(() => accounts.filterRows(inbox.rows));
const filteredRows = computed<readonly Row[]>(() => {
  const matches = parseQuery(query.value, now.value);
  return rows.value.filter((row) => matches(row));
});
const liveGroups = computed<SectionGroup[]>(() =>
  groupSections(filteredRows.value, settings.settings.sections),
);
const summary = computed(() => summariseInbox(filteredRows.value));
const compact = computed(() => appearance.density === "compact");
const recentDays = computed(() => settings.settings.recent_days);

function cloneRow(row: Row): Row {
  return structuredClone(toRaw(row));
}

function findPlacement(
  groups: readonly SectionGroup[],
  key: PullRequestKey,
): { row: Row; section: Section; index: number } | null {
  for (const group of groups) {
    const index = group.rows.findIndex((row) => sameKey(row.key, key));
    if (index >= 0) {
      const row = group.rows[index];
      if (row !== undefined) return { row, section: group.section, index };
    }
  }
  return null;
}

watch(
  [current, liveGroups],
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
    const found = findPlacement(liveGroups.value, active.key);
    if (found === null) return;
    pin.value = {
      key: active.key,
      row: cloneRow(found.row),
      section: found.section,
      index: found.index,
    };
  },
  { immediate: true },
);

const displayedGroups = computed<SectionGroup[]>(() => {
  const groups = liveGroups.value.map((group) => ({
    ...group,
    rows: group.rows.slice(),
  }));
  const activePin = pin.value;
  if (activePin === null) return groups;
  const target = groups.find((group) => group.section === activePin.section);
  if (target === undefined) return groups;
  const cleaned = groups.map((group) => ({
    ...group,
    rows: group.rows.filter((row) => !sameKey(row.key, activePin.key)),
  }));
  const live = rows.value.find((row) => sameKey(row.key, activePin.key));
  const pinnedRow = live ?? activePin.row;
  return cleaned.map((group) => {
    if (group.section !== activePin.section) return group;
    const nextRows = group.rows.slice();
    const index = Math.min(activePin.index, nextRows.length);
    nextRows.splice(index, 0, pinnedRow);
    return { ...group, rows: nextRows };
  });
});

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
  () => summary.value.needYou === 0 && filteredRows.value.length > 0,
);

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
  if (query.value.trim().length > 0 && filteredRows.value.length === 0) {
    return { kind: "search" };
  }
  return { kind: "none" };
});

const openKey = computed(() => (current.value === null ? null : keyText(current.value.key)));

function clearSearch(): void {
  query.value = "";
  searchRef.value?.focus();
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
</script>

<template>
  <PageWithPane>
    <main class="list">
      <header class="list__head">
        <h1 class="list__title">Inbox</h1>
        <span class="list__summary">{{ summary.text }}</span>
        <div class="list__tools">
          <SearchField ref="searchRef" v-model="query" />
          <ViewOptionsPopover :show-sections="true" />
        </div>
      </header>

      <ListBanners />

      <div v-if="emptyState !== null" class="list__empty">
        <ListEmpty :state="emptyState" @clear-search="clearSearch" />
      </div>
      <div v-else class="list__scroll scroll">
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
          @open="openRow"
          @open-ask="openAsk"
          @open-github="openGithub"
          @archive="archiveRow"
        />
        <p v-if="emptyLine.length > 0" class="empties">{{ emptyLine }}</p>
      </div>
    </main>
  </PageWithPane>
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
</style>
