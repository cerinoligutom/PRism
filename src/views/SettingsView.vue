<script setup lang="ts">
import { computed, type Component } from "vue";
import { RouterLink, useRoute } from "vue-router";
import {
  CircleUserRound,
  FolderGit2,
  Inbox,
  Info,
  Palette,
  RefreshCw,
} from "@lucide/vue";

import { useSettingsStore } from "@/stores/settings";
import AboutPanel from "@/views/settings/AboutPanel.vue";
import AccountsPanel from "@/views/settings/AccountsPanel.vue";
import AppearancePanel from "@/views/settings/AppearancePanel.vue";
import InboxPanel from "@/views/settings/InboxPanel.vue";
import RepositoriesPanel from "@/views/settings/RepositoriesPanel.vue";
import SyncPanel from "@/views/settings/SyncPanel.vue";

interface SettingsPanel {
  readonly id: string;
  readonly label: string;
  readonly icon: Component;
  readonly component: Component;
}

const PANELS: readonly SettingsPanel[] = [
  { id: "inbox", label: "Inbox and notifications", icon: Inbox, component: InboxPanel },
  { id: "accounts", label: "Accounts", icon: CircleUserRound, component: AccountsPanel },
  { id: "repositories", label: "Repositories", icon: FolderGit2, component: RepositoriesPanel },
  { id: "sync", label: "Sync", icon: RefreshCw, component: SyncPanel },
  { id: "appearance", label: "Appearance", icon: Palette, component: AppearancePanel },
  { id: "about", label: "About and updates", icon: Info, component: AboutPanel },
];

const route = useRoute();
const settings = useSettingsStore();

const panelId = computed<string>(() => {
  const value = route.params.panel;
  if (typeof value === "string" && PANELS.some((panel) => panel.id === value)) {
    return value;
  }
  return "inbox";
});

const currentPanel = computed<Component>(
  () => PANELS.find((panel) => panel.id === panelId.value)?.component ?? InboxPanel,
);
</script>

<template>
  <main class="settings">
    <header class="list__head">
      <h1 class="list__title">Settings</h1>
    </header>
    <div v-if="settings.loaded" class="settings__body">
      <nav class="settings__nav" aria-label="Settings">
        <RouterLink
          v-for="panel in PANELS"
          :key="panel.id"
          :to="`/settings/${panel.id}`"
          class="sidebar__link"
          :class="{ 'sidebar__link--active': panel.id === panelId }"
        >
          <component :is="panel.icon" class="icon" aria-hidden="true" />
          <span>{{ panel.label }}</span>
        </RouterLink>
      </nav>
      <div class="settings__scroll scroll">
        <div class="settings__panel">
          <component :is="currentPanel" />
        </div>
      </div>
    </div>
  </main>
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

.settings {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  height: 100%;
  background: var(--bg-1);
}

.list__head {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 52px;
  padding: 0 16px 0 20px;
  border-bottom: 1px solid var(--border-1);
  flex: none;
}

.list__title {
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
  white-space: nowrap;
}

.settings__body {
  display: grid;
  grid-template-columns: 216px minmax(0, 1fr);
  flex: 1;
  min-height: 0;
}

.settings__nav {
  padding: 16px 10px 16px 14px;
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-height: 0;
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

.sidebar__link > span {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.settings__scroll {
  overflow: auto;
  min-height: 0;
}

.settings__panel {
  max-width: 704px;
  padding: 22px 32px 64px;
  display: flex;
  flex-direction: column;
  gap: 32px;
}
</style>
