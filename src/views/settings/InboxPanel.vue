<script setup lang="ts">
import { computed, ref, type Component } from "vue";
import {
  Bell,
  CircleCheck,
  Clock,
  Eye,
  Hand,
  LogIn,
  MessageSquare,
  PanelTop,
  TriangleAlert,
  Users,
} from "@lucide/vue";

import type { Signals } from "@/api/types";
import SectionGrip from "@/components/shell/SectionGrip.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import PRismSwitch from "@/components/ui/PRismSwitch.vue";
import { useAtLogin } from "@/composables/useAtLogin";
import { useSections } from "@/composables/useSections";
import {
  atLoginOptionText,
  detectOs,
  notificationOptionText,
  trayIconOptionName,
  trayIconOptionText,
} from "@/lib/platform";
import { SECTION_INFO, sectionName } from "@/lib/sections";
import { recentDaysChoices } from "@/lib/settingsChoices";
import { useSettingsStore } from "@/stores/settings";
import SettingsGroup from "@/views/settings/SettingsGroup.vue";
import SettingsOption from "@/views/settings/SettingsOption.vue";
import SettingsOptions from "@/views/settings/SettingsOptions.vue";
import TrayMenuOptions from "@/views/settings/TrayMenuOptions.vue";

interface SignalRow {
  readonly key: keyof Signals;
  readonly icon: Component;
  readonly name: string;
  readonly text: string;
}

const SIGNAL_ROWS: readonly SignalRow[] = [
  {
    key: "conversations",
    icon: MessageSquare,
    name: "Conversations",
    text: "Mentions, replies and comments that wait for you",
  },
  {
    key: "reviews",
    icon: Eye,
    name: "Reviews",
    text: "Someone asks for your review, or for another look after changes",
  },
  {
    key: "team_reviews",
    icon: Users,
    name: "Team reviews",
    text: "One of your teams is asked to review",
  },
  {
    key: "changes_requested",
    icon: Hand,
    name: "Changes requested",
    text: "Someone requests changes on your pull request",
  },
  {
    key: "problems",
    icon: TriangleAlert,
    name: "Problems",
    text: "Failed checks, conflicts, or a branch rule that blocks your pull request",
  },
  {
    key: "ready",
    icon: CircleCheck,
    name: "Ready to merge",
    text: "Nothing is left but to merge your pull request",
  },
];

const settings = useSettingsStore();
const currentOs = detectOs();
const trayName = trayIconOptionName(currentOs);
const trayText = trayIconOptionText(currentOs);
const {
  state: atLoginState,
  set: setAtLogin,
  openSettings: openLoginSettings,
} = useAtLogin();
const sectionList = ref<HTMLElement | null>(null);
const { sections, defaultOrder, announcement, rowAttrs, step, setVisible, reset } =
  useSections(sectionList);
const notificationsText = computed(() => notificationOptionText(currentOs));
const atLoginText = computed(() =>
  atLoginOptionText(currentOs, atLoginState.value ?? "off", settings.settings.tray_icon),
);

const recentDays = computed(() =>
  recentDaysChoices(settings.settings.recent_days).map((choice) => ({
    value: String(choice.value),
    label: choice.label,
  })),
);

const recentDaysValue = computed(() => String(settings.settings.recent_days));

function setSignal(key: keyof Signals, value: boolean): void {
  void settings.save({
    signals: { ...settings.settings.signals, [key]: value },
  });
}

function setNotifications(value: boolean): void {
  void settings.save({ notifications: value });
}

function setTrayIcon(value: boolean): void {
  void settings.save({ tray_icon: value });
}

function setRecentDays(value: string): void {
  const days = Number(value);
  if (!Number.isFinite(days)) return;
  void settings.save({ recent_days: days });
}
</script>

<template>
  <SettingsGroup title="What gets a dot">
    <template #text>
      A dot marks what's new to you. It counts on the app icon, and it's what
      notifications are about. What's off here still shows in the inbox, without a dot.
    </template>
    <SettingsOptions>
      <SettingsOption
        v-for="row in SIGNAL_ROWS"
        :key="row.key"
        :icon="row.icon"
        :name="row.name"
        :text="row.text"
      >
        <template #control>
          <PRismSwitch
            :model-value="settings.settings.signals[row.key]"
            :aria-label="row.name"
            @update:model-value="(value) => setSignal(row.key, value)"
          />
        </template>
      </SettingsOption>
    </SettingsOptions>
  </SettingsGroup>

  <SettingsGroup title="Notifications">
    <SettingsOptions>
      <SettingsOption
        :icon="Bell"
        name="Desktop notifications"
        :text="notificationsText"
      >
        <template #control>
          <PRismSwitch
            :model-value="settings.settings.notifications"
            aria-label="Desktop notifications"
            @update:model-value="setNotifications"
          />
        </template>
      </SettingsOption>
    </SettingsOptions>
  </SettingsGroup>

  <SettingsGroup title="In the background">
    <SettingsOptions>
      <SettingsOption
        :icon="PanelTop"
        :name="trayName"
        :text="trayText"
      >
        <template #control>
          <PRismSwitch
            :model-value="settings.settings.tray_icon"
            :aria-label="trayName"
            @update:model-value="setTrayIcon"
          />
        </template>
      </SettingsOption>
      <TrayMenuOptions v-if="settings.settings.tray_icon" :os="currentOs" />
      <SettingsOption
        :icon="LogIn"
        name="Open PRism when you log in"
        :text="atLoginText"
      >
        <template #control>
          <PRismButton
            v-if="atLoginState === 'blocked'"
            class="mr-1"
            size="sm"
            @click="openLoginSettings"
          >
            Open System Settings
          </PRismButton>
          <PRismSwitch
            :model-value="atLoginState === 'on'"
            :disabled="atLoginState === null"
            aria-label="Open PRism when you log in"
            @update:model-value="setAtLogin"
          />
        </template>
      </SettingsOption>
    </SettingsOptions>
  </SettingsGroup>

  <SettingsGroup title="Sections">
    <template #text>
      The inbox shows them in this order. Drag a section to move it. A pull request in a hidden
      section is still in the lists on the left.
    </template>
    <template v-if="!defaultOrder" #side>
      <PRismButton variant="ghost" size="sm" @click="reset">
        Back to the usual order
      </PRismButton>
    </template>
    <SettingsOptions>
      <ul ref="sectionList" class="flex flex-col gap-px bg-border-faint">
        <li
          v-for="(setting, index) in sections"
          :key="setting.section"
          v-bind="rowAttrs(index)"
          class="bg-surface-panel forced-colors:not-last:border-b"
        >
          <SettingsOption
            :name="sectionName(setting.section)"
            :text="SECTION_INFO[setting.section].explanation"
          >
            <template #start>
              <SectionGrip
                :section="setting.section"
                class="-mx-1"
                @step="(direction) => step(setting.section, direction)"
              />
            </template>
            <template #control>
              <PRismSwitch
                :model-value="setting.visible"
                :aria-label="`Show ${sectionName(setting.section)}`"
                @update:model-value="(value) => setVisible(setting.section, value)"
              />
            </template>
          </SettingsOption>
        </li>
      </ul>
    </SettingsOptions>
    <p class="sr-only" role="status" aria-live="polite">{{ announcement }}</p>
  </SettingsGroup>

  <SettingsGroup title="Older pull requests">
    <SettingsOptions>
      <SettingsOption
        :icon="Clock"
        name="Fold away pull requests without an update"
        text="Each section says how many it folded away, and shows them with one click"
      >
        <template #control>
          <PRismSelect
            :model-value="recentDaysValue"
            :options="recentDays"
            size="sm"
            aria-label="Fold away pull requests without an update"
            @update:model-value="setRecentDays"
          />
        </template>
      </SettingsOption>
    </SettingsOptions>
  </SettingsGroup>
</template>
