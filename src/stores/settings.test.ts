import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Settings } from "@/api/types";

const backendMock = vi.hoisted(() => ({
  getSettings: vi.fn<() => Promise<Settings>>(),
  saveSettings: vi.fn<(settings: Settings) => Promise<Settings>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useSettingsStore } from "./settings";
import { useToastStore } from "./toast";

function settings(overrides: Partial<Settings> = {}): Settings {
  return {
    sections: [],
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
    tray_menu: { layout: "folded", full_rows: false, row_end: "place", limit: 15 },
    told_it_keeps_running: false,
    last_seen_version: null,
    ...overrides,
  };
}

function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  let reject: (reason: unknown) => void = () => undefined;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

describe("settings store", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.clearAllMocks();
  });

  it("loads the settings document", async () => {
    backendMock.getSettings.mockResolvedValue(settings({ recent_days: 14 }));
    const store = useSettingsStore();
    await store.load();
    expect(store.loaded).toBe(true);
    expect(store.settings.recent_days).toBe(14);
  });

  it("saves optimistically and uses the checked answer", async () => {
    const initial = settings();
    const response = settings({ recent_days: 7, sync_seconds: 30 });
    backendMock.getSettings.mockResolvedValue(initial);
    const pending = deferred<Settings>();
    backendMock.saveSettings.mockReturnValue(pending.promise);
    const store = useSettingsStore();
    await store.load();

    const saving = store.save({ recent_days: 7 });
    expect(store.settings.recent_days).toBe(7);
    expect(backendMock.saveSettings).toHaveBeenCalledWith(
      expect.objectContaining({ recent_days: 7 }),
    );
    pending.resolve(response);
    expect(await saving).toBe(true);
    expect(store.settings).toEqual(response);
  });

  it("puts the old value back and shows a toast when saving fails", async () => {
    backendMock.getSettings.mockResolvedValue(settings({ recent_days: 30 }));
    backendMock.saveSettings.mockRejectedValue(new Error("disk full"));
    const store = useSettingsStore();
    const toast = useToastStore();
    await store.load();

    const saved = await store.save({ recent_days: 7 });
    expect(saved).toBe(false);
    expect(store.settings.recent_days).toBe(30);
    expect(toast.toasts).toHaveLength(1);
    expect(toast.toasts[0]?.message).toBe("Couldn't save settings.");
    expect(toast.toasts[0]?.variant).toBe("danger");
  });

  it("queues saves, sends the screen state and only takes the last answer", async () => {
    const initial = settings();
    backendMock.getSettings.mockResolvedValue(initial);
    const first = deferred<Settings>();
    const second = deferred<Settings>();
    backendMock.saveSettings
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    const store = useSettingsStore();
    await store.load();

    const saveA = store.save({ recent_days: 7 });
    const saveB = store.save({ sync_seconds: 30 });
    expect(store.settings.recent_days).toBe(7);
    expect(store.settings.sync_seconds).toBe(30);
    expect(backendMock.saveSettings).toHaveBeenCalledTimes(1);
    expect(backendMock.saveSettings.mock.calls[0]?.[0]).toMatchObject({
      recent_days: 7,
      sync_seconds: 60,
    });

    first.resolve(settings({ recent_days: 7 }));
    await Promise.resolve();
    await Promise.resolve();
    expect(backendMock.saveSettings).toHaveBeenCalledTimes(2);
    expect(backendMock.saveSettings.mock.calls[1]?.[0]).toMatchObject({
      recent_days: 7,
      sync_seconds: 30,
    });
    expect(store.settings.recent_days).toBe(7);
    expect(store.settings.sync_seconds).toBe(30);

    second.resolve(settings({ recent_days: 7, sync_seconds: 30 }));
    expect(await saveA).toBe(true);
    expect(await saveB).toBe(true);
    expect(store.settings).toEqual(settings({ recent_days: 7, sync_seconds: 30 }));
  });

  it("reloads the backend state after a failure without dropping a queued change", async () => {
    const initial = settings();
    backendMock.getSettings
      .mockResolvedValueOnce(initial)
      .mockResolvedValueOnce(initial);
    const first = deferred<Settings>();
    const second = deferred<Settings>();
    backendMock.saveSettings
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    const store = useSettingsStore();
    const toast = useToastStore();
    await store.load();

    const saveA = store.save({ recent_days: 7 });
    const saveB = store.save({ sync_seconds: 30 });
    first.reject(new Error("disk full"));
    await Promise.resolve();
    await Promise.resolve();
    await Promise.resolve();

    expect(store.settings.recent_days).toBe(30);
    expect(store.settings.sync_seconds).toBe(30);
    expect(backendMock.saveSettings).toHaveBeenCalledTimes(2);
    expect(backendMock.saveSettings.mock.calls[1]?.[0]).toMatchObject({
      recent_days: 30,
      sync_seconds: 30,
    });
    expect(toast.toasts).toHaveLength(1);

    second.resolve(settings({ recent_days: 30, sync_seconds: 30 }));
    expect(await saveA).toBe(false);
    expect(await saveB).toBe(true);
    expect(store.settings).toEqual(settings({ recent_days: 30, sync_seconds: 30 }));
  });
});
