<script lang="ts">
import type { ListName } from "@/api/types";

export type EmptyList = "inbox" | ListName | "view";

export type ListEmptyState =
  | { readonly kind: "loading"; readonly progress: { readonly done: number; readonly total: number } | null }
  | { readonly kind: "none"; readonly list: EmptyList }
  | { readonly kind: "other-lists" }
  | { readonly kind: "archive"; readonly afterDays: number }
  /** `inLists` is how many match in the lists on the left when the inbox has none. */
  | { readonly kind: "search"; readonly inLists?: number };
</script>

<script setup lang="ts">
import { computed } from "vue";

import PRismButton from "@/components/ui/PRismButton.vue";
import PRismEmpty from "@/components/ui/PRismEmpty.vue";
import PRismProgress from "@/components/ui/PRismProgress.vue";

const NONE_TEXT: Record<EmptyList, string> = {
  inbox: "The ones you write, review or are mentioned in show up here.",
  authored: "The ones you write show up here.",
  review_requested: "The ones you or your teams are asked to review show up here.",
  assigned: "The ones assigned to you show up here.",
  involved: "The ones you write, review or are mentioned in show up here.",
  tracked: "The open ones of the repositories you track show up here.",
  all: "The ones you write, review or are mentioned in show up here.",
  view: "The ones that fit this view show up here.",
};

const props = defineProps<{ state: ListEmptyState }>();

const emit = defineEmits<{ "clear-search": [] }>();

const archiveText = computed<string>(() => {
  if (props.state.kind !== "archive") return "";
  if (props.state.afterDays <= 0) return "Pull requests you archive show up here.";
  const days = props.state.afterDays;
  return `Pull requests that were merged or closed move here after ${days} ${days === 1 ? "day" : "days"} without an update.`;
});

const noneText = computed<string>(() =>
  props.state.kind === "none" ? NONE_TEXT[props.state.list] : "",
);

const inLists = computed(() =>
  props.state.kind === "search" ? (props.state.inLists ?? 0) : 0,
);

const inListsText = computed<string>(() => {
  if (inLists.value === 0) return "";
  if (inLists.value === 1) return "1 pull request in the lists on the left does.";
  return `${inLists.value} pull requests in the lists on the left do.`;
});

const chooseRepositories = computed(
  () => props.state.kind === "none" && props.state.list === "tracked",
);
</script>

<template>
  <PRismEmpty
    v-if="props.state.kind === 'loading'"
    title="Getting your pull requests from GitHub"
  >
    <template v-if="props.state.progress !== null">
      <p class="empty__progress-text">
        {{ props.state.progress.done }} of {{ props.state.progress.total }} pull requests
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
    :text="noneText"
  >
    <PRismButton v-if="chooseRepositories" to="/settings/repositories">
      Choose repositories
    </PRismButton>
  </PRismEmpty>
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
  <PRismEmpty
    v-else
    :title="inLists > 0 ? 'Nothing in the inbox matches' : 'Nothing matches'"
    :text="inListsText"
  >
    <PRismButton @click="emit('clear-search')">Clear the search</PRismButton>
  </PRismEmpty>
</template>

<style scoped>
.empty__progress-text {
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
}

.empty__bar {
  width: min(220px, 100%);
}
</style>
