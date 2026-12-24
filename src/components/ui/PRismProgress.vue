<script setup lang="ts">
import { computed } from "vue";

type ProgressTone = "accent" | "ok" | "warning";

interface Props {
  value: number;
  max: number;
  label: string;
  tone?: ProgressTone;
}

const props = withDefaults(defineProps<Props>(), { tone: "accent" });

const percent = computed<number>(() => {
  if (props.max <= 0) return 0;
  return Math.min(100, Math.max(0, (props.value / props.max) * 100));
});
</script>

<template>
  <div
    class="progress"
    role="progressbar"
    :aria-label="props.label"
    aria-valuemin="0"
    :aria-valuemax="props.max"
    :aria-valuenow="props.value"
  >
    <i
      class="progress__bar"
      :class="`progress__bar--${props.tone}`"
      :style="{ width: `${percent}%` }"
    />
  </div>
</template>

<style scoped>
.progress {
  height: 4px;
  border-radius: var(--r-pill);
  background: var(--bg-4);
  overflow: hidden;
}

.progress__bar {
  display: block;
  height: 100%;
  border-radius: var(--r-pill);
  transition: width 0.2s ease-out;
}

.progress__bar--accent {
  background: var(--accent);
}

.progress__bar--ok {
  background: var(--settled);
}

.progress__bar--warning {
  background: var(--warning-mark);
}
</style>
