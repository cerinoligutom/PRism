<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from "vue";

import { backend } from "@/api";
import WhatsNewDialog from "@/components/updates/WhatsNewDialog.vue";
import { changelogHtml, entriesSinceCurrent } from "@/lib/changelog";
import { whatsNewLaunch } from "@/lib/whatsNew";
import { useAccountsStore } from "@/stores/accounts";
import { useSettingsStore } from "@/stores/settings";

const accounts = useAccountsStore();
const settings = useSettingsStore();

const open = ref(false);
const title = ref("What's new");
const body = ref("");
const version = ref("");
const started = ref(false);
let disposed = false;

async function runLaunchChangelog(): Promise<void> {
  if (started.value || !accounts.loaded || !settings.loaded) return;
  if (accounts.accounts.length === 0) return;
  started.value = true;
  let currentVersion = "";
  try {
    currentVersion = (await backend.getAppInfo()).version;
  } catch {
    return;
  }
  if (disposed) return;
  const lastSeen = settings.settings.last_seen_version;
  const decision = whatsNewLaunch({
    accountsLoaded: accounts.loaded,
    settingsLoaded: settings.loaded,
    hasAccount: accounts.accounts.length > 0,
    currentVersion,
    lastSeen,
    entries: entriesSinceCurrent(lastSeen, currentVersion),
  });
  if (decision.kind === "wait") {
    started.value = false;
    return;
  }
  if (decision.kind === "save") {
    void settings.save({ last_seen_version: decision.version });
    return;
  }
  title.value = `What's new in ${decision.version}`;
  body.value = changelogHtml(decision.entries);
  version.value = decision.version;
  open.value = true;
}

watch(
  () => [accounts.loaded, settings.loaded, accounts.accounts.length] as const,
  () => {
    void runLaunchChangelog();
  },
  { immediate: true },
);

watch(open, (isOpen, wasOpen) => {
  if (isOpen || !wasOpen) return;
  const current = version.value;
  version.value = "";
  if (current.length > 0) void settings.save({ last_seen_version: current });
});

onBeforeUnmount(() => {
  disposed = true;
});
</script>

<template>
  <WhatsNewDialog v-model:open="open" :title="title" :html="body" />
</template>
