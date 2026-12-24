<script lang="ts">
export type ListEmptyState =
  | { readonly kind: "loading"; readonly progress: { readonly done: number; readonly total: number } | null }
  | { readonly kind: "none" }
  | { readonly kind: "other-lists" }
  | { readonly kind: "archive"; readonly afterDays: number }
  | { readonly kind: "search" };
</script>

<script setup lang="ts">
import { computed } from "vue";

import PRismButton from "@/components/ui/PRismButton.vue";
import PRismEmpty from "@/components/ui/PRismEmpty.vue";
import PRismProgress from "@/components/ui/PRismProgress.vue";

const props = defineProps<{ state: ListEmptyState }>();

const emit = defineEmits<{ "clear-search": [] }>();

const archiveText = computed<string>(() => {
  if (props.state.kind !== "archive") return "";
  if (props.state.afterDays <= 0) return "Pull requests you archive show up here.";
  const days = props.state.afterDays;
  return `Pull requests that were merged or closed move here after ${days} ${days === 1 ? "day" : "days"} without an update.`;
});
</script>

<template>
  <PRismEmpty
    v-if="props.state.kind === 'loading'"
    title="Getting your pull requests from GitHub"
  >
    <template v-if="props.state.progress !== null">
      <p class="empty__progress-text">
        {{ props.state.progress.done }} of {{ props.state.progress.total }}
      </p>
      <PRismProgress
        class="empty__bar"
        :value="props.state.progress.done"
        :max="props.state.progress.total"
        :label="`Loading pull requests: ${props.state.progress.done} of ${props.state.progress.total}`"
        tone="accent"
      />
    </template>
  </PRismEmpty>
  <PRismEmpty
    v-else-if="props.state.kind === 'none'"
    title="No open pull requests"
    text="The ones you write, review or are mentioned in show up here."
  />
  <PRismEmpty
    v-else-if="props.state.kind === 'other-lists'"
    title="Nothing needs you right now"
    text="Your other pull requests are in the lists on the left."
  />
  <PRismEmpty
    v-else-if="props.state.kind === 'archive'"
    title="The archive is empty"
    :text="archiveText"
  />
  <PRismEmpty v-else title="Nothing matches">
    <PRismButton @click="emit('clear-search')">Clear the search</PRismButton>
  </PRismEmpty>
</template>

<style scoped>
.empty__progress-text {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.empty__bar {
  width: min(220px, 100%);
}
</style>
