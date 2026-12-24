<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { RouterView, useRoute, useRouter } from "vue-router";

import { backend } from "@/api";
import AppSidebar from "@/components/shell/AppSidebar.vue";
import KeyboardShortcutsDialog from "@/components/shell/KeyboardShortcutsDialog.vue";
import PRismToastViewport from "@/components/ui/PRismToastViewport.vue";
import LaunchWhatsNew from "@/components/updates/LaunchWhatsNew.vue";
import { useKeyboardShortcuts } from "@/composables/useKeyboardShortcuts";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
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
const hasAccounts = computed<boolean>(() => accounts.accounts.length > 0);

let stopOpenListener: (() => void) | null = null;
let disposed = false;

async function loadBase(): Promise<void> {
  await Promise.allSettled([accounts.ensureLoaded(), settings.load()]);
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

function followAccounts(has: boolean): void {
  if (!accounts.loaded) return;
  if (has) {
    if (router.currentRoute.value.path === "/welcome") void router.replace("/");
    return;
  }
  if (router.currentRoute.value.path !== "/welcome") void router.replace("/welcome");
}

watch(hasAccounts, followAccounts);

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
  updates.stop();
});

watch(
  () => inbox.newCount,
  (count) => {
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
  <LaunchWhatsNew />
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
