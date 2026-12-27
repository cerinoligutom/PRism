<script setup lang="ts">
import type { AskKind } from "@/api/types";
import AskIcon from "@/components/ui/AskIcon.vue";
import { ASK_ICONS, ASK_TONE } from "@/lib/askIcons";

const props = withDefaults(
  defineProps<{
    kind: AskKind;
    look: "new" | "seen" | "over";
    size?: 18 | 22;
  }>(),
  { size: 18 },
);
</script>

<template>
  <span
    class="ask-mark"
    :class="[
      `tone--${ASK_TONE[props.kind]}`,
      `ask-mark--${props.look}`,
      { 'ask-mark--lg': props.size === 22 },
    ]"
    aria-hidden="true"
  >
    <AskIcon :name="ASK_ICONS[props.kind]" />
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
  color: var(--tone-text);
  background: color-mix(in oklab, var(--tone) 18%, transparent);
  box-shadow: inset 0 0 0 1.5px color-mix(in oklab, var(--tone) 65%, transparent);
}

.ask-mark :deep(svg) {
  display: block;
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}

.ask-mark--new {
  background: var(--tone);
  color: var(--tone-on);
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
