<script setup lang="ts">
import { Monitor, Moon, Sun } from "@lucide/vue";
import { useId } from "vue";
import { useTheme } from "./useTheme";

const OPTIONS = [
  { value: "system", word: "System", icon: Monitor },
  { value: "light", word: "Light", icon: Sun },
  { value: "dark", word: "Dark", icon: Moon },
] as const;

const emit = defineEmits<{ pick: [] }>();

const { theme, choose } = useTheme();
const name = useId();

/** The arrow keys click the radio itself, and that shouldn't close anything. */
function onClick(event: MouseEvent): void {
  if (!(event.target instanceof HTMLInputElement)) emit("pick");
}
</script>

<template>
  <fieldset class="choice">
    <legend class="choice__legend">Theme</legend>
    <div class="choice__options">
      <label
        v-for="option in OPTIONS"
        :key="option.value"
        class="choice__option"
        :class="{ 'choice__option--on': theme === option.value }"
        @click="onClick"
      >
        <input
          class="choice__radio sr-only"
          type="radio"
          :name="name"
          :value="option.value"
          :checked="theme === option.value"
          @change="choose(option.value)"
        />
        <component :is="option.icon" class="i choice__icon" aria-hidden="true" />
        <span class="choice__word">{{ option.word }}</span>
      </label>
    </div>
  </fieldset>
</template>

<style scoped>
.choice {
  min-width: 0;
  margin: 0;
  padding: 0;
  border: 0;
}

.choice__legend {
  padding: 0.25rem 0.6rem 0.35rem;
  color: var(--text-mute);
  font-size: 0.8125rem;
  font-weight: 620;
}

.choice__options {
  display: grid;
  gap: 0.125rem;
}

.choice__option {
  position: relative;
  display: flex;
  align-items: center;
  gap: 0.65rem;
  height: 2.125rem;
  padding-inline: 0.6rem;
  border-radius: 6px;
  color: var(--text-mute);
  font-size: 0.9375rem;
  cursor: pointer;
  transition:
    color var(--quick) var(--settle),
    background-color var(--quick) var(--settle);
}

.choice__option:hover {
  color: var(--text-strong);
}

.choice__option--on,
.choice__option--on:hover {
  background: var(--bg-3);
  color: var(--text-strong);
  font-weight: 600;
}

.choice__icon {
  flex: none;
  width: 1em;
  height: 1em;
}

.choice__word {
  white-space: nowrap;
}

.choice__option:has(.choice__radio:focus-visible) {
  outline: 2px solid var(--accent);
  outline-offset: 3px;
}

/* The phone's menu puts the three next to each other, under a heading like the
 * sidebar's. */
.choice--row .choice__legend {
  margin-bottom: 0.4rem;
  padding: 0 0.75rem;
  color: var(--text-strong);
  font-size: 0.9375rem;
}

.choice--row .choice__options {
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.25rem;
}

.choice--row .choice__option {
  justify-content: center;
}

/* A phone with larger text has no room for three in a row. */
@media (width < 20rem) {
  .choice--row .choice__options {
    grid-template-columns: minmax(0, 1fr);
  }

  .choice--row .choice__option {
    justify-content: start;
    padding-inline: 0.75rem;
  }
}
</style>
