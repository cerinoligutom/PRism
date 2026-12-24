<script setup lang="ts">
import AskIcon from "@/components/ui/AskIcon.vue";
import type { AskIcon as AskIconName } from "@/lib/asks";

const props = withDefaults(
  defineProps<{
    icon: AskIconName;
    look: "new" | "seen" | "over";
    size?: 18 | 22;
  }>(),
  { size: 18 },
);
</script>

<template>
  <span
    class="ask-mark"
    :class="[`ask-mark--${props.look}`, { 'ask-mark--lg': props.size === 22 }]"
    aria-hidden="true"
  >
    <AskIcon :name="props.icon" />
  </span>
</template>

<style scoped>
.ask-mark {
  display: inline-grid;
  place-items: center;
  flex: none;
  width: 18px;
  height: 18px;
  border-radius: var(--r-2);
  color: var(--accent-strong);
  background: color-mix(in oklab, var(--accent) 18%, transparent);
  box-shadow: inset 0 0 0 1.5px color-mix(in oklab, var(--accent) 65%, transparent);
}

.ask-mark :deep(svg) {
  display: block;
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}

.ask-mark--new {
  background: var(--accent);
  color: var(--accent-fg);
  box-shadow: none;
}

.ask-mark--over {
  background: none;
  color: var(--text-disabled);
  box-shadow: none;
}

.ask-mark--lg {
  width: 22px;
  height: 22px;
}

.ask-mark--lg :deep(svg) {
  width: 14px;
  height: 14px;
}
</style>
