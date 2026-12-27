<script setup lang="ts">
import { computed } from "vue";

import type { TrayLayout, TrayMenu, TrayRowEnd } from "@/api/types";
import PRismSegmented from "@/components/ui/PRismSegmented.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import {
  trayRowEndOptionText,
  trayRowsOptionLabels,
  trayRowsOptionText,
  type OsName,
} from "@/lib/platform";
import { trayLimitChoices } from "@/lib/settingsChoices";
import { useSettingsStore } from "@/stores/settings";
import SettingsOption from "@/views/settings/SettingsOption.vue";

const props = defineProps<{ os: OsName }>();

const LAYOUT_OPTIONS = [
  { value: "folded", label: "Folded" },
  { value: "sections", label: "Sections" },
  { value: "list", label: "List" },
] as const;

const LAYOUT_TEXT: Record<TrayLayout, string> = {
  folded: "What's new on top, and a line for each section that opens its pull requests",
  sections: "The sections of the inbox, with what's new marked",
  list: "What's new first, then what waits for you",
};

const ROW_END_OPTIONS = [
  { value: "place", label: "Repository and number" },
  { value: "person", label: "Person" },
  { value: "age", label: "Age" },
  { value: "nothing", label: "Nothing" },
] as const;

const settings = useSettingsStore();

const layoutText = computed(() => LAYOUT_TEXT[settings.settings.tray_menu.layout]);

const rowsOptions = computed(() => {
  const labels = trayRowsOptionLabels(props.os);
  return [
    { value: "false", label: labels[0] },
    { value: "true", label: labels[1] },
  ];
});

const rowsValue = computed(() => String(settings.settings.tray_menu.full_rows));
const rowsText = computed(() =>
  trayRowsOptionText(props.os, settings.settings.tray_menu.full_rows),
);

const rowEndText = computed(() =>
  trayRowEndOptionText(props.os, settings.settings.tray_menu.full_rows),
);

const limitOptions = computed(() =>
  trayLimitChoices(settings.settings.tray_menu.limit).map((choice) => ({
    value: String(choice.value),
    label: choice.label,
  })),
);

const limitValue = computed(() => String(settings.settings.tray_menu.limit));

function saveMenu(changes: Partial<TrayMenu>): void {
  void settings.save({
    tray_menu: { ...settings.settings.tray_menu, ...changes },
  });
}

function isTrayLayout(value: string): value is TrayLayout {
  return LAYOUT_OPTIONS.some((option) => option.value === value);
}

function isTrayRowEnd(value: string): value is TrayRowEnd {
  return ROW_END_OPTIONS.some((option) => option.value === value);
}

function setLayout(value: string): void {
  if (!isTrayLayout(value)) return;
  saveMenu({ layout: value });
}

function setRows(value: string): void {
  if (value !== "false" && value !== "true") return;
  saveMenu({ full_rows: value === "true" });
}

function setRowEnd(value: string): void {
  if (!isTrayRowEnd(value)) return;
  saveMenu({ row_end: value });
}

function setLimit(value: string): void {
  const limit = Number(value);
  if (!Number.isFinite(limit)) return;
  saveMenu({ limit });
}
</script>

<template>
  <SettingsOption part name="Layout" :text="layoutText">
    <template #control>
      <PRismSegmented
        :model-value="settings.settings.tray_menu.layout"
        :options="LAYOUT_OPTIONS"
        size="sm"
        aria-label="Layout"
        @update:model-value="setLayout"
      />
    </template>
  </SettingsOption>
  <SettingsOption part name="Rows" :text="rowsText">
    <template #control>
      <PRismSegmented
        :model-value="rowsValue"
        :options="rowsOptions"
        size="sm"
        aria-label="Rows"
        @update:model-value="setRows"
      />
    </template>
  </SettingsOption>
  <SettingsOption part name="At the end of a row" :text="rowEndText">
    <template #control>
      <PRismSelect
        :model-value="settings.settings.tray_menu.row_end"
        :options="ROW_END_OPTIONS"
        :disabled="settings.settings.tray_menu.full_rows"
        size="sm"
        aria-label="At the end of a row"
        @update:model-value="setRowEnd"
      />
    </template>
  </SettingsOption>
  <SettingsOption
    part
    name="Show at most"
    text='The others are one step away, under a line such as "5 more"'
  >
    <template #control>
      <PRismSelect
        :model-value="limitValue"
        :options="limitOptions"
        size="sm"
        aria-label="Show at most"
        @update:model-value="setLimit"
      />
    </template>
  </SettingsOption>
</template>
