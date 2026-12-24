<script setup lang="ts">
import { computed, ref } from "vue";

import type { Row, Section } from "@/api/types";
import ListGroup from "@/components/shell/ListGroup.vue";
import { splitOlderRows, type SectionGroup } from "@/lib/sections";

const props = defineProps<{
  group: SectionGroup;
  showColumns: boolean;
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
  () => `${split.value.older.length} more without an update in ${props.recentDays} ${props.recentDays === 1 ? "day" : "days"}.`,
);
</script>

<template>
  <ListGroup
    :rows="displayedRows"
    :now="props.now"
    :compact="props.compact"
    :open-key="props.openKey"
    :show-columns="props.showColumns"
    :title="props.group.name"
    :count="props.group.rows.length"
    :fresh="fresh"
    :explanation="props.group.explanation"
    :folded="props.folded"
    @toggle="emit('toggle', props.group.section)"
  >
    <div v-if="split.older.length > 0 && !showOlder" class="inbox-section__older">
      {{ olderLabel }}
      <button type="button" @click="showOlder = true">Show</button>
    </div>
  </ListGroup>
</template>

<style scoped>
.inbox-section__older {
  padding: 9px 16px 9px 58px;
  font-size: var(--fs-11);
  color: var(--text-faint);
  border-bottom: 1px solid var(--border-1);
}

.inbox-section__older button {
  background: none;
  border: 0;
  padding: 0;
  color: var(--text-mute);
  font: inherit;
  text-decoration: underline;
  text-underline-offset: 2px;
  cursor: pointer;
}
</style>
