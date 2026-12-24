<script setup lang="ts">
import { computed, nextTick, ref, type Component } from "vue";
import {
  ArrowDown,
  ArrowUp,
  Bell,
  CircleCheck,
  Clock,
  Eye,
  Hand,
  MessageSquare,
  TriangleAlert,
  Users,
} from "@lucide/vue";

import type { Section, Signals } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import PRismSwitch from "@/components/ui/PRismSwitch.vue";
import { detectOs, notificationOptionText } from "@/lib/platform";
import { SECTION_INFO, sectionName } from "@/lib/sections";
import {
  isDefaultSectionOrder,
  moveSection,
  movedSectionAnnouncement,
  recentDaysChoices,
  resetSectionOrder,
  setSectionVisible,
} from "@/lib/settingsChoices";
import { useSettingsStore } from "@/stores/settings";
import SettingsGroup from "@/views/settings/SettingsGroup.vue";
import SettingsOption from "@/views/settings/SettingsOption.vue";
import SettingsOptions from "@/views/settings/SettingsOptions.vue";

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
const announcement = ref("");
const sectionList = ref<HTMLElement | null>(null);

const sections = computed(() => settings.settings.sections);
const defaultOrder = computed(() => isDefaultSectionOrder(sections.value));
const notificationsText = computed(() => notificationOptionText(currentOs));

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

async function move(section: Section, direction: -1 | 1): Promise<void> {
  const current = sections.value;
  const index = current.findIndex((item) => item.section === section);
  const target = index + direction;
  if (index < 0 || target < 0 || target >= current.length) return;
  const next = moveSection(current, section, direction);
  announcement.value = movedSectionAnnouncement(next, section);
  void settings.save({ sections: next });
  await nextTick();
  const dir = direction === -1 ? "up" : "down";
  const button = sectionList.value?.querySelector<HTMLButtonElement>(
    `button[data-section="${section}"][data-dir="${dir}"]`,
  );
  button?.focus();
}

function setVisible(section: Section, visible: boolean): void {
  void settings.save({
    sections: setSectionVisible(sections.value, section, visible),
  });
}

function resetOrder(): void {
  const next = resetSectionOrder(sections.value);
  void settings.save({ sections: next });
  announcement.value = "Sections are back in the usual order";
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
        :off="!settings.settings.signals[row.key]"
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
        :off="!settings.settings.notifications"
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

  <SettingsGroup title="Sections">
    <template #text>
      The inbox shows them in this order. A pull request in a hidden section is still in the
      lists on the left.
    </template>
    <template v-if="!defaultOrder" #side>
      <PRismButton variant="ghost" size="sm" @click="resetOrder">
        Back to the usual order
      </PRismButton>
    </template>
    <SettingsOptions>
      <div ref="sectionList">
        <SettingsOption
          v-for="(setting, index) in sections"
          :key="setting.section"
          :name="sectionName(setting.section)"
          :text="SECTION_INFO[setting.section].explanation"
          :off="!setting.visible"
          :short="false"
        >
          <template #control>
            <PRismButton
              variant="ghost"
              icon
              :aria-disabled="index === 0 || undefined"
              :aria-label="`Move ${sectionName(setting.section)} up`"
              :data-section="setting.section"
              data-dir="up"
              @click="move(setting.section, -1)"
            >
              <ArrowUp class="icon icon--sm" aria-hidden="true" />
            </PRismButton>
            <PRismButton
              variant="ghost"
              icon
              :aria-disabled="index === sections.length - 1 || undefined"
              :aria-label="`Move ${sectionName(setting.section)} down`"
              :data-section="setting.section"
              data-dir="down"
              @click="move(setting.section, 1)"
            >
              <ArrowDown class="icon icon--sm" aria-hidden="true" />
            </PRismButton>
            <span class="section-gap" aria-hidden="true"></span>
            <PRismSwitch
              :model-value="setting.visible"
              :aria-label="`Show ${sectionName(setting.section)}`"
              @update:model-value="(value) => setVisible(setting.section, value)"
            />
          </template>
        </SettingsOption>
      </div>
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
            aria-label="Fold away pull requests without an update"
            @update:model-value="setRecentDays"
          />
        </template>
      </SettingsOption>
    </SettingsOptions>
  </SettingsGroup>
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

.icon--sm {
  width: 14px;
  height: 14px;
}

.section-gap {
  width: 6px;
}

[aria-disabled="true"] {
  opacity: 0.5;
  cursor: not-allowed;
}

.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}
</style>
