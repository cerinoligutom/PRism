import { defineStore } from "pinia";
import { ref } from "vue";

import { backend } from "@/api";
import type { Settings } from "@/api/types";
import { SECTION_ORDER } from "@/lib/sections";
import { useToastStore } from "@/stores/toast";

function defaultSettings(): Settings {
  return {
    sections: SECTION_ORDER.map((section) => ({ section, visible: true })),
    recent_days: 30,
    signals: {
      conversations: true,
      reviews: true,
      team_reviews: false,
      changes_requested: true,
      problems: true,
      ready: true,
    },
    notifications: true,
    views: [],
    archive_after_days: 30,
    sync_seconds: 60,
    check_for_updates: false,
    last_seen_version: null,
  };
}

function cloneSettings(value: Settings): Settings {
  return {
    ...value,
    sections: value.sections.map((section) => ({ ...section })),
    signals: { ...value.signals },
    views: value.views.map((view) => ({ ...view })),
  };
}

export const useSettingsStore = defineStore("settings", () => {
  const settings = ref<Settings>(defaultSettings());
  const loaded = ref(false);
  const toast = useToastStore();

  async function load(): Promise<void> {
    settings.value = await backend.getSettings();
    loaded.value = true;
  }

  async function save(changes: Partial<Settings>): Promise<boolean> {
    const previous = cloneSettings(settings.value);
    settings.value = { ...settings.value, ...changes };
    try {
      settings.value = await backend.saveSettings(cloneSettings(settings.value));
      return true;
    } catch {
      settings.value = previous;
      toast.show("Couldn't save settings.", { variant: "danger" });
      return false;
    }
  }

  return { settings, loaded, load, save };
});
