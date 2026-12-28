<script setup lang="ts">
/** The five colours side by side, in the order they leave the prism. They come and go as one. */
const TONES = ["stop", "moving", "go", "review", "talk"] as const;
</script>

<template>
  <div class="glow-row passes" aria-hidden="true">
    <i v-for="(tone, i) in TONES" :key="tone" class="glow" :class="`tone--${tone}`" :style="{ '--i': i }" />
  </div>
</template>

<style scoped>
.glow-row {
  position: absolute;
  z-index: -1;
  inset-inline: calc(50% - 50vw);
}

.glow {
  top: 0;
  left: calc(-16% + var(--i) * 19%);
  width: 56%;
  height: 100%;
}
</style>
