<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import {
  Bug,
  CircleAlert,
  CircleArrowUp,
  CodeXml,
  Copy,
  Download,
  ExternalLink,
  LoaderCircle,
  RefreshCw,
  Sparkles,
} from "@lucide/vue";

import { backend } from "@/api";
import type { AppInfo } from "@/api/types";
import WhatsNewDialog from "@/components/updates/WhatsNewDialog.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismLogo from "@/components/ui/PRismLogo.vue";
import PRismSwitch from "@/components/ui/PRismSwitch.vue";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { appInfoCopyLine, appInfoLine } from "@/lib/appInfo";
import {
  changelogHtml,
  fullChangelogEntries,
} from "@/lib/changelog";
import { renderMarkdown } from "@/lib/markdown";
import { checkedAgoLabel } from "@/lib/updates";
import { useSettingsStore } from "@/stores/settings";
import { useToastStore } from "@/stores/toast";
import {
  PRISM_RELEASES_URL,
  useUpdatesStore,
  type UpdateState,
} from "@/stores/updates";
import SettingsGroup from "@/views/settings/SettingsGroup.vue";
import SettingsOption from "@/views/settings/SettingsOption.vue";
import SettingsOptions from "@/views/settings/SettingsOptions.vue";

const PROBLEM_URL = "https://github.com/cerinoligutom/PRism/issues/new";
const SOURCE_URL = "https://github.com/cerinoligutom/PRism";

const updates = useUpdatesStore();
const settings = useSettingsStore();
const toast = useToastStore();
const now = useNowSeconds();

const appInfo = ref<AppInfo | null>(null);
const changelogOpen = ref(false);
const changelogBody = ref("");
const notesOpen = ref(false);
const notesTitle = ref("What's new");
const notesBody = ref("");
const notesFallback = ref("No release notes.");

const state = computed<UpdateState>(() => updates.state);
const currentVersion = computed(() => appInfo.value?.version ?? "");

const updateCallout = computed(() => {
  if (state.value.kind === "available" || state.value.kind === "installing") {
    return {
      kind: "available" as const,
      version: state.value.update.version,
      installed: state.value.kind === "installing",
    };
  }
  if (state.value.kind === "install_failed") {
    return {
      kind: "failed" as const,
      version: state.value.update.version,
      message: state.value.message,
    };
  }
  return null;
});

const statusName = computed<string>(() => {
  switch (state.value.kind) {
    case "checking":
      return "Checking for updates";
    case "up_to_date":
      return "PRism is up to date";
    case "nothing":
      return `PRism ${currentVersion.value} is running`.trim();
    case "available":
    case "installing":
    case "install_failed":
      return `PRism ${currentVersion.value} is running`.trim();
    case "check_failed":
      return `PRism ${currentVersion.value} is running`.trim();
  }
});

const statusText = computed<string>(() => {
  switch (state.value.kind) {
    case "checking":
      return "Asking GitHub...";
    case "up_to_date":
      return checkedAgoLabel(state.value.since, now.value);
    case "available":
    case "installing":
    case "install_failed":
      return checkedAgoLabel(state.value.since, now.value);
    case "check_failed":
      return state.value.message;
    case "nothing":
      return "Not checked yet";
  }
});

const checkFailed = computed(() => state.value.kind === "check_failed");
const checking = computed(() => state.value.kind === "checking");

async function copyInfo(): Promise<void> {
  if (appInfo.value === null) return;
  try {
    await navigator.clipboard.writeText(appInfoCopyLine(appInfo.value));
    toast.show("Copied version information", { variant: "success" });
  } catch {
    toast.show("Couldn't copy.", { variant: "danger" });
  }
}

function setCheckUpdates(value: boolean): void {
  void settings.save({ check_for_updates: value });
}

function openUpdateNotes(): void {
  const update = updates.currentUpdate;
  if (update === null) return;
  notesTitle.value = `What's new in ${update.version}`;
  notesBody.value = renderMarkdown(update.notes ?? "");
  notesFallback.value = "No release notes.";
  notesOpen.value = true;
}

function openFullChangelog(): void {
  changelogBody.value = changelogHtml(fullChangelogEntries());
  changelogOpen.value = true;
}

async function openUrl(url: string): Promise<void> {
  try {
    await backend.openUrl(url);
  } catch {
    toast.show("Couldn't open GitHub.", { variant: "danger" });
  }
}

onMounted(async () => {
  try {
    appInfo.value = await backend.getAppInfo();
  } catch {
    toast.show("Couldn't load app information.", { variant: "danger" });
  }
});
</script>

<template>
  <div class="about">
    <PRismLogo class="about__logo" />
    <div class="about__text">
      <div class="about__name">
        PRism{{ appInfo === null ? "" : ` ${appInfo.version}` }}
      </div>
      <div v-if="appInfo !== null" class="option__text">
        {{ appInfoLine(appInfo) }}
      </div>
    </div>
    <PRismButton
      v-if="appInfo !== null"
      class="about__copy"
      variant="ghost"
      icon
      aria-label="Copy version information"
      @click="copyInfo"
    >
      <Copy class="icon icon--sm" aria-hidden="true" />
    </PRismButton>
  </div>

  <SettingsGroup title="Updates">
    <div
      v-if="updateCallout?.kind === 'available'"
      class="callout callout--info hint-row"
      role="status"
    >
      <CircleArrowUp class="icon" aria-hidden="true" />
      <span>
        <b>PRism {{ updateCallout.version }} is available.</b>
        Installing it restarts PRism.
      </span>
      <PRismButton size="sm" variant="ghost" @click="openUpdateNotes">
        What's new
      </PRismButton>
      <PRismButton
        size="sm"
        variant="primary"
        :disabled="updateCallout.installed"
        :aria-busy="updateCallout.installed"
        @click="updates.install()"
      >
        <LoaderCircle
          v-if="updateCallout.installed"
          class="icon icon--xs spinner"
          aria-hidden="true"
        />
        Install and restart
      </PRismButton>
    </div>

    <div
      v-else-if="updateCallout?.kind === 'failed'"
      class="callout callout--danger hint-row"
      role="alert"
    >
      <CircleAlert class="icon" aria-hidden="true" />
      <span>{{ updateCallout.message }}</span>
      <PRismButton size="sm" variant="ghost" @click="openUpdateNotes">
        What's new
      </PRismButton>
      <PRismButton size="sm" variant="primary" @click="updates.install()">
        Try again
      </PRismButton>
      <PRismButton size="sm" @click="openUrl(PRISM_RELEASES_URL)">
        Download from GitHub
        <ExternalLink class="icon icon--xs" aria-hidden="true" />
      </PRismButton>
    </div>

    <SettingsOptions>
      <SettingsOption
        :icon="Download"
        name="Check for updates automatically"
        text="Shortly after the start and every 6 hours. Nothing is installed until you say so."
        :off="!settings.settings.check_for_updates"
      >
        <template #control>
          <PRismSwitch
            :model-value="settings.settings.check_for_updates"
            aria-label="Check for updates automatically"
            @update:model-value="setCheckUpdates"
          />
        </template>
      </SettingsOption>
      <SettingsOption :icon="RefreshCw" :name="statusName">
        <template #text>
          <span v-if="checkFailed" role="alert">{{ statusText }}</span>
          <template v-else>{{ statusText }}</template>
        </template>
        <template #control>
          <PRismButton
            size="sm"
            :disabled="checking"
            :aria-busy="checking"
            @click="updates.check()"
          >
            Check now
          </PRismButton>
        </template>
      </SettingsOption>
    </SettingsOptions>
  </SettingsGroup>

  <SettingsGroup title="More">
    <SettingsOptions>
      <SettingsOption
        :icon="Sparkles"
        name="What's new"
        text="What changed in each version"
      >
        <template #control>
          <PRismButton size="sm" @click="openFullChangelog">Open</PRismButton>
        </template>
      </SettingsOption>
      <SettingsOption
        :icon="Bug"
        name="Report a problem"
        text="Opens a new issue on GitHub"
      >
        <template #control>
          <PRismButton size="sm" @click="openUrl(PROBLEM_URL)">
            Report
            <ExternalLink class="icon icon--xs" aria-hidden="true" />
          </PRismButton>
        </template>
      </SettingsOption>
      <SettingsOption
        :icon="CodeXml"
        name="Source code"
        text="github.com/cerinoligutom/PRism"
      >
        <template #control>
          <PRismButton size="sm" @click="openUrl(SOURCE_URL)">
            Open
            <ExternalLink class="icon icon--xs" aria-hidden="true" />
          </PRismButton>
        </template>
      </SettingsOption>
    </SettingsOptions>
  </SettingsGroup>

  <WhatsNewDialog
    v-model:open="changelogOpen"
    title="What's new"
    :html="changelogBody"
  />
  <WhatsNewDialog
    v-model:open="notesOpen"
    :title="notesTitle"
    :html="notesBody"
    :fallback="notesFallback"
  />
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

.icon--xs {
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}

.about {
  display: flex;
  align-items: center;
  gap: 16px;
}

.about__logo {
  width: 48px;
  height: 48px;
  color: var(--text-strong);
  flex: none;
}

.about__text {
  min-width: 0;
}

.about__name {
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
}

.about__copy {
  margin-left: auto;
}

.option__text {
  font-size: var(--fs-11);
  line-height: 1.45;
  color: var(--text-faint);
}

.callout {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px;
  padding: 9px 12px;
  border-radius: var(--r-3);
  font-size: var(--fs-12);
  line-height: 1.45;
  background: var(--warning-bg);
  color: var(--text);
}

.callout > .icon {
  color: var(--warning);
}

.callout--info {
  background: var(--info-bg);
}

.callout--info > .icon {
  color: var(--info);
}

.callout--danger {
  background: var(--danger-bg);
}

.callout--danger > .icon {
  color: var(--danger);
}

.callout .btn {
  margin-left: auto;
  flex: none;
}

.callout .btn + .btn {
  margin-left: 0;
}

.hint-row {
  margin-top: 12px;
}

.spinner {
  animation: about-spin 1.1s linear infinite;
}

@keyframes about-spin {
  to {
    transform: rotate(360deg);
  }
}

@media (prefers-reduced-motion: reduce) {
  .spinner {
    animation: none;
  }
}
</style>
