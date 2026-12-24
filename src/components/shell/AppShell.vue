<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { RouterView } from "vue-router";

import { backend } from "@/api";
import AppSidebar from "@/components/shell/AppSidebar.vue";
import KeyboardShortcutsDialog from "@/components/shell/KeyboardShortcutsDialog.vue";
import PRismToastViewport from "@/components/ui/PRismToastViewport.vue";
import { useKeyboardShortcuts } from "@/composables/useKeyboardShortcuts";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { useAccountsStore } from "@/stores/accounts";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";
import { useSyncStore } from "@/stores/sync";

const inbox = useInboxStore();
const sync = useSyncStore();
const accounts = useAccountsStore();
const settings = useSettingsStore();
const open = useOpenPullRequest();
const shortcutsOpen = ref(false);

useKeyboardShortcuts({
  openShortcuts: () => {
    shortcutsOpen.value = true;
  },
});

let stopOpenListener: (() => void) | null = null;
let disposed = false;

async function loadBase(): Promise<void> {
  await Promise.allSettled([accounts.load(), settings.load()]);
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

onMounted(() => {
  inbox.start();
  sync.start();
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
  <div class="shell">
    <AppSidebar />
    <RouterView />
  </div>
  <PRismToastViewport />
  <KeyboardShortcutsDialog v-model:open="shortcutsOpen" />
</template>

<style scoped>
.shell {
  display: grid;
  grid-template-columns: 224px minmax(0, 1fr);
  height: 100vh;
  width: 100%;
  min-height: 0;
}
</style>
