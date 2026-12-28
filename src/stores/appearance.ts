import { defineStore } from "pinia";
import { ref, watch } from "vue";

import { backend } from "@/api";
import { useSystemDark } from "@/composables/useSystemDark";

export type ThemeMode = "dark" | "light" | "system";
export type Density = "comfortable" | "compact";
export type TextSize = "default" | "large" | "extra-large";

export interface AccentHue {
  /** OKLCH hue in degrees (0-360). */
  readonly h: number;
  /** OKLCH chroma. */
  readonly c: number;
}

export interface NamedAccentPreset extends AccentHue {
  readonly name: string;
}

export const ACCENT_PRESET_LIST: readonly NamedAccentPreset[] = [
  { name: "Magenta", h: 320, c: 0.14 },
  { name: "Violet", h: 270, c: 0.18 },
  { name: "Blue", h: 240, c: 0.12 },
  { name: "Green", h: 145, c: 0.18 },
  { name: "Amber", h: 80, c: 0.15 },
  { name: "Red", h: 25, c: 0.18 },
];

export function isAccentPreset(accent: AccentHue, preset: AccentHue): boolean {
  return accent.h === preset.h && accent.c === preset.c;
}

const DEFAULT_ACCENT: AccentHue = { h: 320, c: 0.14 };
const STORAGE_KEY = "prism:appearance:v1";

interface PersistedState {
  readonly mode: ThemeMode;
  readonly density: Density;
  readonly textSize: TextSize;
  readonly accent: AccentHue;
}

const DEFAULT_STATE: PersistedState = {
  mode: "system",
  density: "comfortable",
  textSize: "default",
  accent: DEFAULT_ACCENT,
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function clampHue(value: number): number {
  if (!Number.isFinite(value)) return DEFAULT_ACCENT.h;
  const wrapped = ((value % 360) + 360) % 360;
  return Math.round(wrapped);
}

function normaliseDensity(value: unknown): Density {
  if (value === "compact" || value === "tight") return "compact";
  return "comfortable";
}

function normaliseTextSize(value: unknown): TextSize {
  if (value === "large" || value === "extra-large") return value;
  return "default";
}

function normaliseAccent(value: unknown): AccentHue {
  if (!isRecord(value)) return DEFAULT_ACCENT;
  const h = typeof value.h === "number" ? clampHue(value.h) : DEFAULT_ACCENT.h;
  const c =
    typeof value.c === "number" && Number.isFinite(value.c) && value.c >= 0
      ? value.c
      : DEFAULT_ACCENT.c;
  return { h, c };
}

function readPersisted(): PersistedState {
  if (typeof window === "undefined") return DEFAULT_STATE;
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw === null) return DEFAULT_STATE;
    const parsed: unknown = JSON.parse(raw);
    if (!isRecord(parsed)) return DEFAULT_STATE;
    const mode =
      parsed.mode === "dark" || parsed.mode === "light" || parsed.mode === "system"
        ? parsed.mode
        : DEFAULT_STATE.mode;
    return {
      mode,
      density: normaliseDensity(parsed.density),
      textSize: normaliseTextSize(parsed.textSize),
      accent: normaliseAccent(parsed.accent),
    };
  } catch {
    return DEFAULT_STATE;
  }
}

export const useAppearanceStore = defineStore("appearance", () => {
  const mode = ref<ThemeMode>(DEFAULT_STATE.mode);
  const density = ref<Density>(DEFAULT_STATE.density);
  const textSize = ref<TextSize>(DEFAULT_STATE.textSize);
  const accent = ref<AccentHue>({ ...DEFAULT_STATE.accent });
  const previewHue = ref<number | null>(null);
  const osPrefersDark = useSystemDark();
  let lastWindowTheme: ThemeMode | null = null;

  function effectiveTheme(): "dark" | "light" {
    if (mode.value === "system") return osPrefersDark.value ? "dark" : "light";
    return mode.value;
  }

  function applyToDocument(): void {
    if (typeof document === "undefined") return;
    const root = document.documentElement;
    root.dataset.theme = effectiveTheme();
    root.dataset.density = density.value;
    root.dataset.textSize = textSize.value;
    root.style.setProperty(
      "--accent-h",
      String(previewHue.value ?? accent.value.h),
    );
    root.style.setProperty("--accent-c", String(accent.value.c));
  }

  function persist(): void {
    const payload: PersistedState = {
      mode: mode.value,
      density: density.value,
      textSize: textSize.value,
      accent: { ...accent.value },
    };
    try {
      window.localStorage.setItem(STORAGE_KEY, JSON.stringify(payload));
    } catch {
      // Storage may be off; the look still holds for this session.
    }
  }

  function hydrate(): void {
    const stored = readPersisted();
    mode.value = stored.mode;
    density.value = stored.density;
    textSize.value = stored.textSize;
    accent.value = { ...stored.accent };
    previewHue.value = null;
    applyToDocument();
    persist();
    syncWindowTheme();
  }

  function syncWindowTheme(force = false): void {
    if (!force && lastWindowTheme === mode.value) return;
    lastWindowTheme = mode.value;
    void backend.setTheme(mode.value).catch(() => undefined);
  }

  watch(
    [mode, density, textSize, accent],
    () => {
      applyToDocument();
      persist();
    },
    { deep: true },
  );

  watch(osPrefersDark, () => {
    if (mode.value === "system") {
      applyToDocument();
      syncWindowTheme(true);
    }
  });

  watch(
    mode,
    () => {
      syncWindowTheme();
    },
    { flush: "sync" },
  );

  function setMode(next: ThemeMode): void {
    mode.value = next;
  }

  function setDensity(next: Density): void {
    density.value = next;
  }

  function setTextSize(next: TextSize): void {
    textSize.value = next;
  }

  function setAccent(next: AccentHue): void {
    previewHue.value = null;
    accent.value = { h: clampHue(next.h), c: next.c };
  }

  function setAccentHue(hue: number): void {
    previewHue.value = null;
    accent.value = { ...accent.value, h: clampHue(hue) };
  }

  /** Apply a hue while a slider is moving without writing storage yet. */
  function previewAccentHue(hue: number): void {
    previewHue.value = clampHue(hue);
    applyToDocument();
  }

  return {
    mode,
    density,
    textSize,
    accent,
    hydrate,
    setMode,
    setDensity,
    setTextSize,
    setAccent,
    setAccentHue,
    previewAccentHue,
  };
});
