<script setup lang="ts">
import { computed, ref } from "vue";

import type { Row, Section } from "@/api/types";
import ListGroup from "@/components/shell/ListGroup.vue";
import { splitOlderRows, type SectionGroup } from "@/lib/sections";

const props = defineProps<{
  group: SectionGroup;
  folded: boolean;
  recentDays: number;
  now: number;
  compact: boolean;
  openKey: string | null;
}>();

const emit = defineEmits<{
  toggle: [section: Section];
}>();

const showOlder = ref(false);

const split = computed(() => splitOlderRows(props.group.rows, props.recentDays, props.now));
const displayedRows = computed<readonly Row[]>(() =>
  showOlder.value ? props.group.rows : split.value.recent,
);
const fresh = computed(() => props.group.rows.filter((row) => row.is_new).length);
const olderLabel = computed(
  () => `${split.value.older.length} more without an update in ${props.recentDays} ${props.recentDays === 1 ? "day" : "days"}`,
);
</script>

<template>
  <ListGroup
    :rows="displayedRows"
    :now="props.now"
    :compact="props.compact"
    :open-key="props.openKey"
    :title="props.group.name"
    :count="props.group.rows.length"
    :fresh="fresh"
    :explanation="props.group.explanation"
    :folded="props.folded"
    :sums="false"
    @toggle="emit('toggle', props.group.section)"
  >
    <div v-if="split.older.length > 0 && !showOlder" class="inbox-section__older">
      <span>{{ olderLabel }}</span>
      <button type="button" class="text-button" @click="showOlder = true">Show</button>
    </div>
    <div v-else-if="split.older.length > 0" class="inbox-section__older">
      <button type="button" class="text-button" @click="showOlder = false">Show fewer</button>
    </div>
  </ListGroup>
</template>

<style scoped>
.inbox-section__older {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px calc(16px - var(--bar)) 6px 56px;
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  line-height: 24px;
  color: var(--text-faint);
  border-bottom: 1px solid var(--border-1);
}
</style>
