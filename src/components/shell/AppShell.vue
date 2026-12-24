<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { RouterView, useRoute, useRouter } from "vue-router";

import { backend } from "@/api";
import AppSidebar from "@/components/shell/AppSidebar.vue";
import KeyboardShortcutsDialog from "@/components/shell/KeyboardShortcutsDialog.vue";
import PRismToastViewport from "@/components/ui/PRismToastViewport.vue";
import WhatsNewDialog from "@/components/updates/WhatsNewDialog.vue";
import { useKeyboardShortcuts } from "@/composables/useKeyboardShortcuts";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { changelogHtml, entriesSinceCurrent } from "@/lib/changelog";
import { welcomeRedirect } from "@/lib/routing";
import { whatsNewLaunch } from "@/lib/whatsNew";
import { useAccountsStore } from "@/stores/accounts";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";
import { useSyncStore } from "@/stores/sync";
import { useUpdatesStore } from "@/stores/updates";

const route = useRoute();
const router = useRouter();
const inbox = useInboxStore();
const sync = useSyncStore();
const accounts = useAccountsStore();
const settings = useSettingsStore();
const updates = useUpdatesStore();
const open = useOpenPullRequest();
const shortcutsOpen = ref(false);

useKeyboardShortcuts({
  openShortcuts: () => {
    shortcutsOpen.value = true;
  },
});

const isWelcome = computed<boolean>(() => route.path === "/welcome");
const whatsNewOpen = ref(false);
const whatsNewTitle = ref("What's new");
const whatsNewBody = ref("");
const whatsNewVersion = ref("");

let stopOpenListener: (() => void) | null = null;
let disposed = false;
let launchChecked = false;
let autoCheckTimer: number | null = null;
let autoCheckInterval: number | null = null;

async function runLaunchChangelog(): Promise<void> {
  if (launchChecked || !accounts.loaded || !settings.loaded) return;
  if (accounts.accounts.length === 0) return;
  launchChecked = true;
  let version = "";
  try {
    version = (await backend.getAppInfo()).version;
  } catch {
    return;
  }
  if (disposed) return;
  const lastSeen = settings.settings.last_seen_version;
  const decision = whatsNewLaunch({
    accountsLoaded: accounts.loaded,
    settingsLoaded: settings.loaded,
    hasAccount: accounts.accounts.length > 0,
    currentVersion: version,
    lastSeen,
    entries: entriesSinceCurrent(lastSeen, version),
  });
  if (decision.kind === "wait") return;
  if (decision.kind === "save") {
    void settings.save({ last_seen_version: decision.version });
    return;
  }
  whatsNewTitle.value = `What's new in ${decision.version}`;
  whatsNewBody.value = changelogHtml(decision.entries);
  whatsNewVersion.value = decision.version;
  whatsNewOpen.value = true;
}

function stopAutoCheck(): void {
  if (autoCheckTimer !== null) {
    window.clearTimeout(autoCheckTimer);
    autoCheckTimer = null;
  }
  if (autoCheckInterval !== null) {
    window.clearInterval(autoCheckInterval);
    autoCheckInterval = null;
  }
}

function syncAutoCheck(): void {
  stopAutoCheck();
  if (disposed || !settings.loaded || !settings.settings.check_for_updates) return;
  if (typeof window === "undefined") return;
  autoCheckTimer = window.setTimeout(() => {
    autoCheckTimer = null;
    if (!disposed) void updates.check();
  }, 1000);
  autoCheckInterval = window.setInterval(() => {
    if (!disposed) void updates.check();
  }, 6 * 60 * 60 * 1000);
}

async function loadBase(): Promise<void> {
  await Promise.allSettled([accounts.ensureLoaded(), settings.load()]);
  if (disposed) return;
  await runLaunchChangelog();
  syncAutoCheck();
}

async function takePendingOpen(): Promise<void> {
  try {
    const request = await backend.takeOpenRequest();
    if (request !== null && !disposed) {
      await open.open(request.pull_request, request.ask);
    }
  } catch {
    // A missing open request is not worth interrupting startup for.
  }
}

function followAccounts(): void {
  if (!accounts.loaded) return;
  const target = welcomeRedirect(route.path, {
    loaded: accounts.loaded,
    accountCount: accounts.accounts.length,
  });
  if (target !== null) void router.replace(target);
}

watch(whatsNewOpen, (isOpen, wasOpen) => {
  if (isOpen || !wasOpen) return;
  const version = whatsNewVersion.value;
  whatsNewVersion.value = "";
  if (version.length > 0) void settings.save({ last_seen_version: version });
});

watch(
  () => settings.settings.check_for_updates,
  () => {
    if (settings.loaded) syncAutoCheck();
  },
);

watch(
  () => [accounts.loaded, accounts.accounts.length, route.path] as const,
  () => {
    followAccounts();
  },
  { immediate: true },
);

onMounted(() => {
  inbox.start();
  sync.start();
  updates.start();
  void loadBase();
  stopOpenListener = backend.on("open-pull-request", (request) => {
    void open.open(request.pull_request, request.ask);
  });
  void takePendingOpen();
});

onBeforeUnmount(() => {
  disposed = true;
  stopOpenListener?.();
  stopOpenListener = null;
  stopAutoCheck();
  updates.stop();
});

watch(
  () => inbox.newCount,
  (count) => {
    if (typeof document === "undefined") return;
    document.title = count > 0 ? `(${count}) PRism` : "PRism";
  },
  { immediate: true },
);
</script>

<template>
  <div class="shell" :class="{ 'shell--welcome': isWelcome }">
    <AppSidebar v-if="!isWelcome" />
    <RouterView />
  </div>
  <PRismToastViewport />
  <WhatsNewDialog
    v-model:open="whatsNewOpen"
    :title="whatsNewTitle"
    :html="whatsNewBody"
  />
  <KeyboardShortcutsDialog v-model:open="shortcutsOpen" />
</template>

<style scoped>
.shell {
  display: grid;
  grid-template-columns: 224px minmax(0, 1fr);
  height: 100vh;
  width: 100%;
  min-height: 0;
  min-width: 0;
}

.shell--welcome {
  grid-template-columns: minmax(0, 1fr);
}
</style>
