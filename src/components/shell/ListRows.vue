<script setup lang="ts">
import type { Row } from "@/api/types";
import InboxRow from "@/components/inbox/InboxRow.vue";
import { useRowActions } from "@/composables/useRowActions";
import { keyText } from "@/lib/keys";

const props = withDefaults(
  defineProps<{
    rows: readonly Row[];
    now: number;
    compact: boolean;
    openKey: string | null;
    archived?: boolean;
  }>(),
  { archived: false },
);

const actions = useRowActions();
</script>

<template>
  <ul class="list-rows">
    <li v-for="row in props.rows" :key="keyText(row.key)">
      <InboxRow
        :row="row"
        :now="props.now"
        :compact="props.compact"
        :archived="props.archived"
        :open="props.openKey === keyText(row.key)"
        @open="actions.openRow"
        @open-ask="actions.openAsk"
        @open-url="actions.openUrl"
        @archive="actions.archiveRow"
        @take-out="actions.takeOutRow"
      />
    </li>
  </ul>
</template>

<style scoped>
.list-rows {
  list-style: none;
  margin: 0;
  padding: 0;
}
</style>
