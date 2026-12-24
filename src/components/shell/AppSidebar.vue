<script setup lang="ts">
import { computed } from "vue";
import { RouterLink, useRoute } from "vue-router";
import {
  Archive,
  Bookmark,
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
import { useNowSeconds } from "@/composables/useNowSeconds";
import { filterRows, inList, listName, SIDEBAR_LISTS } from "@/lib/lists";
import { useAccountsStore } from "@/stores/accounts";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";
import { useUpdatesStore } from "@/stores/updates";

const route = useRoute();
const accounts = useAccountsStore();
const inbox = useInboxStore();
const settings = useSettingsStore();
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

const savedViews = computed(() => settings.settings.views);
const updateVersion = computed(() => updates.availableVersion);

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

function onAccountChange(event: Event): void {
  const target = event.target;
  if (!(target instanceof HTMLSelectElement)) return;
  accounts.select(target.value === "" ? null : Number(target.value));
}
</script>

<template>
  <nav class="sidebar" aria-label="Main">
    <div class="sidebar__brand">
      <svg
        class="sidebar__logo"
        viewBox="0 0 32 32"
        fill="none"
        aria-hidden="true"
      >
        <line
          x1="2"
          y1="16"
          x2="9.5"
          y2="16"
          stroke="currentColor"
          stroke-width="1.6"
          stroke-linecap="round"
          opacity="0.55"
        />
        <path
          d="M16 4 L28 26 L4 26 Z"
          stroke="currentColor"
          stroke-width="1.6"
          stroke-linejoin="round"
          fill="none"
        />
        <line
          x1="20.5"
          y1="17.5"
          x2="30"
          y2="11"
          stroke="var(--danger)"
          stroke-width="1.6"
          stroke-linecap="round"
        />
        <line
          x1="21"
          y1="19"
          x2="30"
          y2="16"
          stroke="var(--warning)"
          stroke-width="1.6"
          stroke-linecap="round"
        />
        <line
          x1="21.5"
          y1="20.5"
          x2="30"
          y2="21"
          stroke="var(--success)"
          stroke-width="1.6"
          stroke-linecap="round"
        />
        <line
          x1="22"
          y1="22"
          x2="29"
          y2="26"
          stroke="var(--accent)"
          stroke-width="1.6"
          stroke-linecap="round"
        />
      </svg>
      <span>PRism</span>
    </div>

    <label v-if="accounts.accounts.length > 1" class="sidebar__account">
      <span class="sidebar__account-label">Account</span>
      <select
        class="sidebar__account-select"
        :value="accounts.selectedId === null ? '' : String(accounts.selectedId)"
        @change="onAccountChange"
      >
        <option value="">All accounts</option>
        <option
          v-for="account in accounts.accounts"
          :key="account.id"
          :value="String(account.id)"
        >
          {{ account.label }}
        </option>
      </select>
    </label>

    <div class="sidebar__group">
      <RouterLink
        to="/"
        class="sidebar__link"
        :class="{ 'sidebar__link--active': isInboxActive() }"
      >
        <Inbox class="icon" aria-hidden="true" />
        <span>Inbox</span>
        <span v-if="newCount > 0" class="sidebar__new">{{ newCount }}</span>
      </RouterLink>
      <RouterLink
        to="/activity"
        class="sidebar__link"
        :class="{ 'sidebar__link--active': isPathActive('/activity') }"
      >
        <History class="icon" aria-hidden="true" />
        <span>Activity</span>
      </RouterLink>
    </div>

    <div class="sidebar__title">Pull requests</div>
    <div class="sidebar__group">
      <RouterLink
        v-for="list in SIDEBAR_LISTS"
        :key="list"
        :to="`/list/${list}`"
        class="sidebar__link"
        :class="{ 'sidebar__link--active': isListActive(list) }"
      >
        <component :is="LIST_ICONS[list]" class="icon" aria-hidden="true" />
        <span>{{ listName(list) }}</span>
        <span class="sidebar__count">{{ listCount(list) }}</span>
      </RouterLink>
    </div>

    <template v-if="savedViews.length > 0">
      <div class="sidebar__title">Views</div>
      <div class="sidebar__group">
        <RouterLink
          v-for="view in savedViews"
          :key="view.id"
          :to="`/view/${view.id}`"
          class="sidebar__link"
          :class="{ 'sidebar__link--active': isViewActive(view) }"
        >
          <Bookmark class="icon" aria-hidden="true" />
          <span class="sidebar__view-name">{{ view.name }}</span>
          <span class="sidebar__count">{{ viewCount(view) }}</span>
        </RouterLink>
      </div>
    </template>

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
.icon {
  width: 16px;
  height: 16px;
  flex: none;
  stroke: currentColor;
  fill: none;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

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

.sidebar__account-select {
  height: 28px;
  padding: 0 8px;
  border-radius: var(--r-2);
  border: 1px solid var(--border-2);
  background: var(--bg-3);
  color: var(--text);
  font-family: var(--font-sans);
  font-size: var(--fs-11);
  min-width: 0;
}

.sidebar__group {
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.sidebar__title {
  padding: 16px 8px 5px;
  font-size: var(--fs-10);
  font-weight: 600;
  color: var(--text-faint);
}

.sidebar__link {
  display: flex;
  align-items: center;
  gap: 9px;
  height: 30px;
  padding: 0 8px;
  border-radius: var(--r-2);
  color: var(--text-mute);
  font-size: var(--fs-12);
  font-weight: 500;
  text-decoration: none;
  min-width: 0;
}

.sidebar__link:hover {
  background: var(--bg-3);
  color: var(--text);
}

.sidebar__link .icon {
  color: var(--text-faint);
}

.sidebar__link--active {
  background: var(--bg-4);
  color: var(--text-strong);
}

.sidebar__link--active .icon {
  color: var(--accent);
}

.sidebar__link > span:first-of-type {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.sidebar__view-name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.sidebar__count {
  margin-left: auto;
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  font-weight: 500;
  line-height: 1;
  color: var(--text-faint);
  font-variant-numeric: tabular-nums;
}

.sidebar__new {
  margin-left: auto;
  min-width: 18px;
  height: 18px;
  padding: 0 5px;
  display: inline-grid;
  place-items: center;
  border-radius: 9px;
  background: var(--accent);
  color: var(--accent-fg);
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  font-weight: 600;
  line-height: 1;
}

.sidebar__foot {
  margin-top: auto;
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
