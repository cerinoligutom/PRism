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
    tray_icon: true,
    tray_menu: {
      layout: "folded",
      full_rows: false,
      row_end: "place",
      limit: 15,
    },
    told_it_keeps_running: false,
    last_seen_version: null,
  };
}

function cloneSettings(value: Settings): Settings {
  return {
    ...value,
    sections: value.sections.map((section) => ({ ...section })),
    signals: { ...value.signals },
    tray_menu: { ...value.tray_menu },
    views: value.views.map((view) => ({ ...view })),
  };
}

function plain<T>(value: T): T {
  return JSON.parse(JSON.stringify(value));
}

interface SaveTask {
  readonly seq: number;
  readonly changes: Partial<Settings>;
  readonly resolve: (ok: boolean) => void;
}

export const useSettingsStore = defineStore("settings", () => {
  const settings = ref<Settings>(defaultSettings());
  const loaded = ref(false);
  const toast = useToastStore();
  const tasks: SaveTask[] = [];
  let sequence = 0;
  let draining = false;

  async function load(): Promise<void> {
    settings.value = await backend.getSettings();
    loaded.value = true;
  }

  async function performSave(task: SaveTask): Promise<void> {
    const snapshot = cloneSettings(settings.value);
    try {
      const saved = await backend.saveSettings(snapshot);
      if (task.seq === sequence) settings.value = cloneSettings(saved);
      task.resolve(true);
    } catch {
      try {
        const latest = cloneSettings(await backend.getSettings());
        let next = latest;
        for (const queued of tasks) {
          next = { ...next, ...queued.changes };
        }
        settings.value = next;
      } catch {
        // Leave the screen as it is when the backend cannot be read either.
      }
      toast.show("Couldn't save settings.", { variant: "danger" });
      task.resolve(false);
    }
  }

  async function drain(): Promise<void> {
    try {
      while (tasks.length > 0) {
        const task = tasks.shift();
        if (task === undefined) break;
        await performSave(task);
      }
    } finally {
      draining = false;
    }
  }

  function save(changes: Partial<Settings>): Promise<boolean> {
    const stored = plain(changes);
    settings.value = { ...settings.value, ...stored };
    const seq = ++sequence;
    return new Promise<boolean>((resolve) => {
      tasks.push({ seq, changes: stored, resolve });
      if (draining) return;
      draining = true;
      void drain();
    });
  }

  return { settings, loaded, load, save };
});
