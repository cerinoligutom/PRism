<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import {
  Bug,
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
import PRismCallout from "@/components/ui/PRismCallout.vue";
import PRismIconButton from "@/components/ui/PRismIconButton.vue";
import PRismLogo from "@/components/ui/PRismLogo.vue";
import PRismSwitch from "@/components/ui/PRismSwitch.vue";
import { useOpenLink } from "@/composables/useOpenLink";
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
const { openLink } = useOpenLink();
const now = useNowSeconds();

const appInfo = ref<AppInfo | null>(null);
const changelogOpen = ref(false);
const changelogBody = ref("");
const notesOpen = ref(false);
const notesTitle = ref("What's new");
const notesBody = ref("");
const notesFallback = ref("No release notes.");

const state = computed<UpdateState>(() => updates.state);

const updateCallout = computed(() => {
  if (state.value.kind === "available" || state.value.kind === "installing") {
    return {
      kind: "available" as const,
      version: state.value.update.version,
      installing: state.value.kind === "installing",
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
    default:
      return "Check for updates";
  }
});

const statusText = computed<string>(() => {
  switch (state.value.kind) {
    case "checking":
      return "Asking GitHub";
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
    toast.show("Version information copied", { variant: "success" });
  } catch {
    toast.show("Couldn't copy the version information.", { variant: "danger" });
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
    <PRismIconButton
      v-if="appInfo !== null"
      class="about__copy"
      label="Copy version information"
      size="sm"
      @click="copyInfo"
    >
      <Copy class="icon icon--sm" aria-hidden="true" />
    </PRismIconButton>
  </div>

  <SettingsGroup title="Updates">
    <PRismCallout
      v-if="updateCallout?.kind === 'available'"
      variant="info"
      :icon="CircleArrowUp"
      class="hint-row"
      role="status"
    >
      <span>
        <b>PRism {{ updateCallout.version }} is available.</b>
        Installing it restarts PRism.
      </span>
      <template #actions>
        <PRismButton size="sm" variant="ghost" @click="openUpdateNotes">
          What's new
        </PRismButton>
        <PRismButton
          size="sm"
          variant="primary"
          :disabled="updateCallout.installing"
          :aria-busy="updateCallout.installing"
          @click="updates.install()"
        >
          <LoaderCircle
            v-if="updateCallout.installing"
            class="icon icon--xs icon--spin"
            aria-hidden="true"
          />
          Install and restart
        </PRismButton>
      </template>
    </PRismCallout>

    <PRismCallout
      v-else-if="updateCallout?.kind === 'failed'"
      variant="danger"
      class="hint-row"
      role="alert"
    >
      <span>{{ updateCallout.message }}</span>
      <template #actions>
        <PRismButton size="sm" variant="ghost" @click="openUpdateNotes">
          What's new
        </PRismButton>
        <PRismButton size="sm" variant="primary" @click="updates.install()">
          Try again
        </PRismButton>
        <PRismButton size="sm" @click="openLink(PRISM_RELEASES_URL)">
          Download from GitHub
          <ExternalLink class="icon icon--xs" aria-hidden="true" />
        </PRismButton>
      </template>
    </PRismCallout>

    <SettingsOptions>
      <SettingsOption
        :icon="Download"
        name="Check for updates automatically"
        text="Shortly after the start and every 6 hours. Nothing is installed until you say so."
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
            <LoaderCircle
              v-if="checking"
              class="icon icon--xs icon--spin"
              aria-hidden="true"
            />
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
          <PRismButton size="sm" @click="openLink(PROBLEM_URL)">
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
          <PRismButton size="sm" @click="openLink(SOURCE_URL)">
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

.hint-row {
  margin-top: 12px;
}
</style>
