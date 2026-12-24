<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { RouterView, useRoute, useRouter } from "vue-router";

import { backend } from "@/api";
import AppSidebar from "@/components/shell/AppSidebar.vue";
import KeyboardShortcutsDialog from "@/components/shell/KeyboardShortcutsDialog.vue";
import PRismToastViewport from "@/components/ui/PRismToastViewport.vue";
import LaunchWhatsNew from "@/components/updates/LaunchWhatsNew.vue";
import { useKeyboardShortcuts } from "@/composables/useKeyboardShortcuts";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { loadFonts } from "@/lib/fonts";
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

/** The router's guard picks the first page. This follows what comes later. */
watch(hasAccounts, (has) => {
  const onWelcome = router.currentRoute.value.path === "/welcome";
  if (accounts.loaded && has === onWelcome) void router.replace(has ? "/" : "/welcome");
});

/** The window stays hidden until there's something to see in it, in PRism's own font. */
async function showWindow(): Promise<void> {
  await Promise.allSettled([
    accounts.ensureLoaded(),
    settings.load(),
    inbox.start(),
    loadFonts(),
  ]);
  await nextTick();
  if (disposed) return;
  try {
    const request = await backend.pageReady();
    if (request !== null && !disposed) {
      await open.open(request.pull_request, request.ask);
    }
  } catch {
    // The app shows the window by itself after a few seconds.
  }
}

onMounted(() => {
  stopOpenListener = backend.on("open-pull-request", (request) => {
    void open.open(request.pull_request, request.ask);
  });
  sync.start();
  updates.start();
  void showWindow();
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
