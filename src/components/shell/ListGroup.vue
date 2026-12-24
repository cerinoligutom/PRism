<script setup lang="ts">
import { computed, useId } from "vue";

import type { Row, Section } from "@/api/types";
import GroupHead from "@/components/shell/GroupHead.vue";
import ListRows from "@/components/shell/ListRows.vue";
import OpenAll from "@/components/shell/OpenAll.vue";

const props = withDefaults(
  defineProps<{
    rows: readonly Row[];
    now: number;
    compact: boolean;
    openKey: string | null;
    title?: string;
    count?: number;
    fresh?: number;
    explanation?: string;
    folded?: boolean;
    archived?: boolean;
    sums?: boolean;
    section?: Section;
  }>(),
  {
    title: "Pull requests",
    count: undefined,
    fresh: undefined,
    explanation: undefined,
    folded: undefined,
    archived: false,
    sums: true,
    section: undefined,
  },
);

const emit = defineEmits<{
  toggle: [];
}>();

const titleId = useId();
const bodyId = useId();
const isFolded = computed(() => props.folded === true);
const count = computed(() => props.count ?? props.rows.length);
const fresh = computed(
  () => props.fresh ?? props.rows.filter((row) => row.is_new).length,
);
/** Nothing in the archive needs anyone. */
const showSums = computed(() => props.sums && !props.archived);
const needYou = computed(() =>
  showSums.value ? props.rows.filter((row) => row.asks.length > 0).length : 0,
);
const failing = computed(() =>
  showSums.value ? props.rows.filter((row) => row.checks.state === "failed").length : 0,
);
</script>

<template>
  <section class="list-group" data-row-group :aria-labelledby="titleId">
    <GroupHead
      :title="props.title"
      :title-id="titleId"
      :controls="bodyId"
      :folded="props.folded"
      :count="count"
      :fresh="fresh"
      :need-you="needYou"
      :failing="failing"
      :explanation="props.explanation"
      :section="props.section"
      @toggle="emit('toggle')"
    >
      <OpenAll :rows="props.rows" />
    </GroupHead>

    <div v-if="!isFolded" :id="bodyId">
      <ListRows
        :rows="props.rows"
        :now="props.now"
        :compact="props.compact"
        :open-key="props.openKey"
        :archived="props.archived"
      />
      <slot />
    </div>
  </section>
</template>

<style scoped>
.list-group + .list-group :deep(.group-head) {
  border-top: 1px solid var(--border-1);
  margin-top: -1px;
}
</style>
