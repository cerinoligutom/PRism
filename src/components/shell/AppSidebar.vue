<script setup lang="ts">
import { computed } from "vue";
import { RouterLink, useRoute } from "vue-router";
import {
  Archive,
  BookOpen,
  Bookmark,
  ChartColumn,
  CircleArrowUp,
  Eye,
  FolderGit2,
  GitPullRequest,
  History,
  Inbox,
  MessageSquare,
  Settings,
  UserCheck,
} from "@lucide/vue";

import type { ListName, View } from "@/api/types";
import SyncStatus from "@/components/shell/SyncStatus.vue";
import PRismLogo from "@/components/ui/PRismLogo.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { firstSyncRunning } from "@/lib/emptyState";
import { formatNumber } from "@/lib/format";
import { filterRows, inList, listName, SIDEBAR_LISTS } from "@/lib/lists";
import { newCountTip } from "@/lib/tips";
import { useAccountsStore } from "@/stores/accounts";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";
import { useSyncStore } from "@/stores/sync";
import { useUpdatesStore } from "@/stores/updates";

const route = useRoute();
const accounts = useAccountsStore();
const inbox = useInboxStore();
const settings = useSettingsStore();
const sync = useSyncStore();
const updates = useUpdatesStore();
const now = useNowSeconds();

const LIST_ICONS = {
  authored: GitPullRequest,
  review_requested: Eye,
  assigned: UserCheck,
  involved: MessageSquare,
  tracked: FolderGit2,
} as const;

const visibleRows = computed(() => accounts.filterRows(inbox.rows));

const newCount = computed(
  () => visibleRows.value.filter((row) => row.is_new).length,
);

const updateVersion = computed(() => updates.availableVersion);
const unknownCounts = computed(
  () => !inbox.loaded || firstSyncRunning(sync.statuses),
);

function listCount(list: ListName): number {
  return visibleRows.value.filter(
    (row) => row.state === "open" && inList(row, list),
  ).length;
}

function viewCount(view: View): number {
  return filterRows(visibleRows.value, {
    list: view.list,
    query: view.query,
    now: now.value,
  }).length;
}

function countLabel(count: number): string | null {
  if (count === 0 && unknownCounts.value) return null;
  return formatNumber(count);
}

const listEntries = computed(() =>
  SIDEBAR_LISTS.map((list) => ({
    list,
    name: listName(list),
    icon: LIST_ICONS[list],
    count: countLabel(listCount(list)),
  })),
);

const viewEntries = computed(() =>
  settings.settings.views.map((view) => ({
    view,
    count: countLabel(viewCount(view)),
  })),
);

function isInboxActive(): boolean {
  return route.path === "/";
}

function isListActive(list: ListName): boolean {
  return route.path === `/list/${list}`;
}

function isViewActive(view: View): boolean {
  return route.path === `/view/${view.id}`;
}

function isPathActive(path: string): boolean {
  return route.path === path || route.path.startsWith(`${path}/`);
}

const accountOptions = computed(() => [
  { value: "all", label: "All accounts" },
  ...accounts.accounts.map((account) => ({
    value: String(account.id),
    label: account.label,
  })),
]);

const accountValue = computed(() =>
  accounts.selectedId === null ? "all" : String(accounts.selectedId),
);

function onAccountChange(value: string): void {
  const id = value === "all" ? null : Number(value);
  if (id !== null && (!Number.isInteger(id) || id <= 0)) return;
  accounts.select(id);
}
</script>

<template>
  <nav class="sidebar" aria-label="Main">
    <div class="sidebar__brand">
      <PRismLogo class="sidebar__logo" />
      <span>PRism</span>
    </div>

    <div v-if="accounts.accounts.length > 1" class="sidebar__account">
      <span class="sidebar__account-label">Account</span>
      <div class="sidebar__account-picker">
        <PRismSelect
          :model-value="accountValue"
          :options="accountOptions"
          aria-label="Account"
          @update:model-value="onAccountChange"
        />
      </div>
    </div>

    <div class="sidebar__lists scroll">
      <div class="sidebar__group">
        <RouterLink
          to="/"
          class="sidebar__link"
          :class="{ 'sidebar__link--active': isInboxActive() }"
        >
          <Inbox class="icon" aria-hidden="true" />
          <span>Inbox</span>
          <PRismTooltip v-if="newCount > 0" v-bind="newCountTip(newCount)" side="right" :as-child="true">
            <span class="new-count sidebar__new">{{ formatNumber(newCount) }}</span>
          </PRismTooltip>
        </RouterLink>
        <RouterLink
          to="/activity"
          class="sidebar__link"
          :class="{ 'sidebar__link--active': isPathActive('/activity') }"
        >
          <History class="icon" aria-hidden="true" />
          <span>Activity</span>
        </RouterLink>
        <RouterLink
          to="/stats"
          class="sidebar__link"
          :class="{ 'sidebar__link--active': isPathActive('/stats') }"
        >
          <ChartColumn class="icon" aria-hidden="true" />
          <span>Stats</span>
        </RouterLink>
      </div>

      <div class="sidebar__title">Pull requests</div>
      <div class="sidebar__group">
        <RouterLink
          v-for="entry in listEntries"
          :key="entry.list"
          :to="`/list/${entry.list}`"
          class="sidebar__link"
          :class="{ 'sidebar__link--active': isListActive(entry.list) }"
        >
          <component :is="entry.icon" class="icon" aria-hidden="true" />
          <span>{{ entry.name }}</span>
          <span v-if="entry.count !== null" class="sidebar__count">{{ entry.count }}</span>
        </RouterLink>
      </div>

      <template v-if="viewEntries.length > 0">
        <div class="sidebar__title">Views</div>
        <div class="sidebar__group">
          <RouterLink
            v-for="entry in viewEntries"
            :key="entry.view.id"
            :to="`/view/${entry.view.id}`"
            class="sidebar__link"
            :class="{ 'sidebar__link--active': isViewActive(entry.view) }"
          >
            <Bookmark class="icon" aria-hidden="true" />
            <span class="sidebar__view-name">{{ entry.view.name }}</span>
            <span v-if="entry.count !== null" class="sidebar__count">{{ entry.count }}</span>
          </RouterLink>
        </div>
      </template>
    </div>

    <div class="sidebar__foot">
      <RouterLink
        to="/archive"
        class="sidebar__link"
        :class="{ 'sidebar__link--active': isPathActive('/archive') }"
      >
        <Archive class="icon" aria-hidden="true" />
        <span>Archive</span>
      </RouterLink>
      <RouterLink
        to="/guide"
        class="sidebar__link"
        :class="{ 'sidebar__link--active': isPathActive('/guide') }"
      >
        <BookOpen class="icon" aria-hidden="true" />
        <span>Guide</span>
      </RouterLink>
      <RouterLink
        to="/settings"
        class="sidebar__link"
        :class="{ 'sidebar__link--active': isPathActive('/settings') }"
      >
        <Settings class="icon" aria-hidden="true" />
        <span>Settings</span>
      </RouterLink>
      <RouterLink
        v-if="updateVersion !== null"
        to="/settings/about"
        class="sidebar__link sidebar__update"
      >
        <CircleArrowUp class="icon" aria-hidden="true" />
        <span>Update to {{ updateVersion }}</span>
      </RouterLink>
      <SyncStatus />
    </div>
  </nav>
</template>

<style scoped>
.sidebar {
  display: flex;
  flex-direction: column;
  min-height: 0;
  background: var(--bg-2);
  border-right: 1px solid var(--border-1);
  padding: 14px 10px 10px;
}

.sidebar__brand {
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 0 8px 14px;
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
}

.sidebar__logo {
  width: 22px;
  height: 22px;
  flex: none;
}

.sidebar__account {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 0 8px 10px;
}

.sidebar__account-label {
  font-size: var(--fs-10);
  font-weight: 600;
  color: var(--text-faint);
}

.sidebar__account-picker :deep(.select) {
  width: 100%;
  min-width: 0;
}

.sidebar__group {
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.sidebar__lists {
  flex: 1 1 auto;
  min-height: 0;
  margin: -3px -10px 0;
  padding: 3px calc(10px - var(--bar)) 3px 10px;
}

.sidebar__title {
  padding: 16px 8px 5px;
  font-size: var(--fs-10);
  font-weight: 600;
  color: var(--text-faint);
}

.sidebar__view-name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.sidebar__count {
  margin-left: auto;
  font-size: var(--fs-10);
  font-weight: 500;
  line-height: 1;
  color: var(--text-faint);
  font-variant-numeric: tabular-nums;
}

.sidebar__foot {
  flex: none;
  padding-top: 10px;
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.sidebar__update {
  color: var(--accent-strong);
}

.sidebar__update .icon {
  color: var(--accent);
}
</style>
