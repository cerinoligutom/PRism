<script setup lang="ts">
import { withBase } from "vitepress";
import { computed } from "vue";
import shots from "../../shots.json";

export type ShotName = keyof typeof shots;

const THEMES = ["dark", "light"] as const;

/**
 * A picture of the app in both themes. CSS shows the one that fits.
 *
 * Both have to be lazy: a browser loads a lazy picture only when it has a box, so
 * nobody downloads the other one.
 */
const props = defineProps<{
  name: ShotName;
  alt: string;
}>();

const size = computed(() => shots[props.name]);
const file = (theme: (typeof THEMES)[number]): string =>
  withBase(`/shots/${props.name}-${theme}.webp`);
</script>

<template>
  <div class="shot">
    <img
      v-for="theme in THEMES"
      :key="theme"
      :class="`shot__image--${theme}`"
      loading="lazy"
      :src="file(theme)"
      :alt="alt"
      :width="size.width"
      :height="size.height"
    />
  </div>
</template>

<style scoped>
.shot__image--light { display: none; }
.shot__image--dark { display: block; }

:root[data-theme="light"] .shot__image--light { display: block; }
:root[data-theme="light"] .shot__image--dark { display: none; }
</style>
