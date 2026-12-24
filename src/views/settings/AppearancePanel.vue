<script setup lang="ts">
import { ref, watch } from "vue";
import { Droplet, Rows3, SunMoon } from "@lucide/vue";
import { SliderRoot, SliderThumb } from "reka-ui";

import PRismSegmented from "@/components/ui/PRismSegmented.vue";
import {
  ACCENT_PRESET_LIST,
  isAccentPreset,
  useAppearanceStore,
} from "@/stores/appearance";
import SettingsGroup from "@/views/settings/SettingsGroup.vue";
import SettingsOption from "@/views/settings/SettingsOption.vue";
import SettingsOptions from "@/views/settings/SettingsOptions.vue";

const appearance = useAppearanceStore();
const hue = ref(appearance.accent.h);

const themeOptions = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

const densityOptions = [
  { value: "comfortable", label: "Comfortable" },
  { value: "compact", label: "Compact" },
];

function onTheme(value: string): void {
  if (value === "system" || value === "light" || value === "dark") {
    appearance.setMode(value);
  }
}

function onDensity(value: string): void {
  if (value === "comfortable" || value === "compact") {
    appearance.setDensity(value);
  }
}

function onHue(value: number[] | undefined): void {
  const next = value?.[0];
  if (typeof next !== "number") return;
  hue.value = next;
  appearance.previewAccentHue(next);
}

function onHueCommit(value: number[] | undefined): void {
  const next = value?.[0];
  if (typeof next !== "number") return;
  hue.value = next;
  appearance.setAccentHue(next);
}

function isPresetOn(preset: { readonly h: number; readonly c: number }): boolean {
  return isAccentPreset({ h: hue.value, c: appearance.accent.c }, preset);
}

function choosePreset(preset: { readonly h: number; readonly c: number }): void {
  hue.value = preset.h;
  appearance.setAccent({ h: preset.h, c: preset.c });
}

function swatchStyle(h: number, c: number): Record<string, string> {
  return { "--h": String(h), "--c": String(c) };
}

watch(
  () => appearance.accent.h,
  (next) => {
    hue.value = next;
  },
);
</script>

<template>
  <SettingsGroup title="Appearance">
    <SettingsOptions>
      <SettingsOption :icon="SunMoon" name="Theme">
        <template #control>
          <PRismSegmented
            :model-value="appearance.mode"
            :options="themeOptions"
            size="sm"
            aria-label="Theme"
            @update:model-value="onTheme"
          />
        </template>
      </SettingsOption>
      <SettingsOption
        :icon="Rows3"
        name="Density"
        text="Compact shows more pull requests at once"
      >
        <template #control>
          <PRismSegmented
            :model-value="appearance.density"
            :options="densityOptions"
            size="sm"
            aria-label="Density"
            @update:model-value="onDensity"
          />
        </template>
      </SettingsOption>
      <SettingsOption
        :icon="Droplet"
        name="Accent colour"
        text="For what needs you, what's new, links and the open row"
      >
        <template #control>
          <div class="accent-control">
            <div class="swatches" role="group" aria-label="Accent presets">
              <button
                v-for="preset in ACCENT_PRESET_LIST"
                :key="preset.name"
                type="button"
                class="swatch"
                :class="{ 'swatch--on': isPresetOn(preset) }"
                :style="swatchStyle(preset.h, preset.c)"
                :aria-label="`${preset.name} accent`"
                :aria-pressed="isPresetOn(preset)"
                @click="choosePreset(preset)"
              ></button>
            </div>
            <SliderRoot
              class="hue"
              :model-value="[hue]"
              :min="0"
              :max="359"
              :step="1"
              @update:model-value="onHue"
              @value-commit="onHueCommit"
            >
              <SliderThumb class="hue__thumb" aria-label="Accent hue" />
            </SliderRoot>
          </div>
        </template>
      </SettingsOption>
    </SettingsOptions>
  </SettingsGroup>
</template>

<style scoped>
.accent-control {
  display: flex;
  flex-direction: column;
  gap: 14px;
  align-items: flex-end;
  padding: 8px 4px 6px 0;
}

.swatches {
  display: flex;
  gap: 8px;
}

.swatch {
  width: 24px;
  height: 24px;
  border-radius: 50%;
  border: 0;
  padding: 0;
  background: oklch(0.72 var(--c) var(--h));
  cursor: pointer;
}

.swatch--on {
  box-shadow:
    0 0 0 2px var(--bg-2),
    0 0 0 4px var(--text-strong);
}

.hue {
  position: relative;
  display: block;
  width: 208px;
  height: 10px;
  border-radius: 5px;
  background: linear-gradient(
    90deg in oklch longer hue,
    oklch(0.72 0.14 0),
    oklch(0.72 0.14 360)
  );
  touch-action: none;
  user-select: none;
}

.hue__thumb {
  display: block;
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: oklch(0.72 var(--accent-c) var(--accent-h));
  border: 3px solid var(--text-strong);
  box-shadow: 0 1px 3px rgb(0 0 0 / 0.4);
  top: -4px;
  cursor: grab;
}
</style>
