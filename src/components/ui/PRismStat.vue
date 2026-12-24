<script setup lang="ts">
import { computed, type Component } from "vue";

import type { Tone } from "@/lib/tones";

const props = withDefaults(
  defineProps<{
    icon: Component;
    tone: Tone;
    label: string;
    value: string;
    /** Smaller, right behind the value: the second unit of a duration, or "%". */
    rest?: string | null;
    size?: "md" | "lg";
    /** It has been waiting for a week. */
    old?: boolean;
  }>(),
  { rest: null, size: "md", old: false },
);

const rest = computed(() => {
  if (props.rest === null) return "";
  return props.rest === "%" ? "%" : ` ${props.rest}`;
});
</script>

<template>
  <div class="stat" :class="[`stat--${props.size}`, `tone--${props.tone}`]">
    <span class="stat__label">
      <component :is="props.icon" class="stat__icon" aria-hidden="true" />
      <span class="stat__name">{{ props.label }}</span>
    </span>
    <span class="stat__value" :class="{ 'stat__value--old': props.old }">{{ props.value }}<span v-if="rest !== ''" class="stat__rest">{{ rest }}</span></span>
    <span v-if="$slots.default" class="stat__note"><slot /></span>
  </div>
</template>

<style scoped>
.stat {
  display: flex;
  flex-direction: column;
  min-width: 0;
  padding: 9px 11px 10px;
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  background: var(--bg-2);
  --surface: var(--bg-2);
}

.stat__label {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  font-size: var(--fs-11);
  line-height: 16px;
  color: var(--text-faint);
  white-space: nowrap;
}

.stat__name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.stat__icon {
  display: block;
  flex: none;
  width: 13px;
  height: 13px;
  stroke-width: 2.25;
  color: var(--tone);
}

.stat__value {
  height: 24px;
  margin-top: 3px;
  font-size: 1.125rem;
  font-weight: 600;
  letter-spacing: -0.01em;
  line-height: 24px;
  color: var(--text-strong);
  white-space: pre;
}

.stat__value--old {
  color: var(--warning);
}

.stat__rest {
  font-size: var(--fs-12);
  letter-spacing: 0;
  color: var(--text-mute);
}

.stat__value--old .stat__rest {
  color: inherit;
}

.stat__note {
  display: flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
  min-height: 15px;
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  line-height: 15px;
  color: var(--text-faint);
}

.stat--lg {
  padding: 10px 13px 11px;
}

.stat--lg .stat__label {
  gap: 7px;
  line-height: 18px;
  color: var(--text-mute);
}

.stat--lg .stat__icon {
  width: 15px;
  height: 15px;
}

.stat--lg .stat__value {
  height: 30px;
  margin-top: 5px;
  font-size: var(--fs-24);
  letter-spacing: -0.015em;
  line-height: 30px;
}

.stat--lg .stat__note {
  min-height: 16px;
  margin-top: 2px;
  line-height: 16px;
}
</style>
