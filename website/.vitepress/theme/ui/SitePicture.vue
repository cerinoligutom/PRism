<script setup lang="ts">
import { withBase } from "vitepress";
import { computed } from "vue";
import shots from "../../shots.json";

export type ShotName = keyof typeof shots;

/** A picture of the app from `pnpm screenshots`, dark or light as the system is. */
const props = defineProps<{
  name: ShotName;
  alt: string;
  /** For a picture that's on screen from the start. The others load when they come near. */
  eager?: boolean;
}>();

const size = computed(() => shots[props.name]);
const file = (theme: "dark" | "light"): string => withBase(`/shots/${props.name}-${theme}.webp`);
</script>

<template>
  <picture>
    <source media="(prefers-color-scheme: dark)" :srcset="file('dark')" />
    <img
      :loading="eager ? 'eager' : 'lazy'"
      :src="file('light')"
      :alt="alt"
      :width="size.width"
      :height="size.height"
    />
  </picture>
</template>
