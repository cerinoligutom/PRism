<script setup lang="ts">
import { computed, ref, watch, type Component } from "vue";
import { RouterLink, useRoute } from "vue-router";
import {
  CircleUserRound,
  FolderGit2,
  Inbox,
  Info,
  Palette,
  RefreshCw,
} from "@lucide/vue";

import PageHead from "@/components/shell/PageHead.vue";
import { useWidth } from "@/composables/useWidth";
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

/** With less room than this, the navigation is above the settings and not beside them. */
const MIN_BESIDE = 720;

const route = useRoute();
const settings = useSettingsStore();

const rootEl = ref<HTMLElement | null>(null);
const width = useWidth(rootEl);
const narrow = computed(() => width.value > 0 && width.value < MIN_BESIDE);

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

const scrollEl = ref<HTMLElement | null>(null);

watch(
  panelId,
  () => {
    if (scrollEl.value !== null) scrollEl.value.scrollTop = 0;
  },
  { flush: "post" },
);
</script>

<template>
  <main ref="rootEl" class="settings" :class="{ 'settings--narrow': narrow }">
    <PageHead title="Settings" />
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
      <div ref="scrollEl" class="settings__scroll scroll">
        <div class="settings__panel">
          <component :is="currentPanel" />
        </div>
      </div>
    </div>
  </main>
</template>

<style scoped>
.settings {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  height: 100%;
  background: var(--bg-1);
}

.settings__body {
  display: grid;
  grid-template-columns: 216px minmax(0, 1fr);
  flex: 1;
  min-height: 0;
}

.settings__nav {
  padding: 16px 10px 16px 12px;
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-height: 0;
}

.settings__scroll {
  min-height: 0;
}

.settings__panel {
  max-width: 704px;
  padding: 22px 32px 64px;
  display: flex;
  flex-direction: column;
  gap: 32px;
}

.settings--narrow .settings__body {
  grid-template-columns: minmax(0, 1fr);
  grid-template-rows: auto minmax(0, 1fr);
}

.settings--narrow .settings__nav {
  flex-flow: row wrap;
  gap: 2px;
  padding: 8px 12px;
  border-bottom: 1px solid var(--border-1);
}

.settings--narrow .settings__panel {
  padding: 16px 20px 48px;
}
</style>
