<script setup lang="ts">
import { hasToken, toggleToken } from "@/lib/query";

const props = defineProps<{ query: string }>();

const emit = defineEmits<{
  "update:query": [value: string];
}>();

const CHIPS: readonly { readonly token: string; readonly label: string }[] = [
  { token: "is:failing", label: "Failing" },
  { token: "is:unresolved", label: "Unresolved" },
  { token: "is:draft", label: "Draft" },
  { token: "is:unassigned", label: "Unassigned" },
  { token: "is:stale", label: "Stale" },
];

function toggle(token: string): void {
  emit("update:query", toggleToken(props.query, token));
}
</script>

<template>
  <div class="filter-chips" role="group" aria-label="Filter pull requests">
    <button
      v-for="chip in CHIPS"
      :key="chip.token"
      type="button"
      class="chip"
      :class="{ active: hasToken(props.query, chip.token) }"
      :aria-pressed="hasToken(props.query, chip.token)"
      :aria-label="`${chip.label} (${chip.token})`"
      @click="toggle(chip.token)"
    >
      {{ chip.label }}
    </button>
  </div>
</template>

<style scoped>
.filter-chips {
  display: inline-flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
}
</style>
