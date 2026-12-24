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

const props = defineProps<{ state: ListEmptyState }>();

const emit = defineEmits<{ "clear-search": [] }>();

const percent = computed<number>(() => {
  if (props.state.kind !== "loading" || props.state.progress === null) return 0;
  const { done, total } = props.state.progress;
  if (total <= 0) return 0;
  return Math.min(100, Math.max(0, Math.round((done / total) * 100)));
});

const archiveText = computed<string>(() => {
  if (props.state.kind !== "archive") return "";
  if (props.state.afterDays <= 0) return "Pull requests you archive show up here.";
  const days = props.state.afterDays;
  return `Pull requests that were merged or closed move here after ${days} ${days === 1 ? "day" : "days"} without an update.`;
});
</script>

<template>
  <div class="empty">
    <template v-if="props.state.kind === 'loading'">
      <h2 class="empty__title">Getting your pull requests from GitHub</h2>
      <template v-if="props.state.progress !== null">
        <p class="empty__progress-text">
          {{ props.state.progress.done }} of {{ props.state.progress.total }}
        </p>
        <div
          class="empty__bar"
          role="progressbar"
          aria-valuemin="0"
          :aria-valuemax="props.state.progress.total"
          :aria-valuenow="props.state.progress.done"
          :aria-label="`Loading pull requests: ${props.state.progress.done} of ${props.state.progress.total}`"
        >
          <i :style="{ width: `${percent}%` }" />
        </div>
      </template>
    </template>
    <template v-else-if="props.state.kind === 'none'">
      <h2 class="empty__title">No open pull requests</h2>
      <p class="empty__text">The ones you write, review or are mentioned in show up here.</p>
    </template>
    <template v-else-if="props.state.kind === 'other-lists'">
      <h2 class="empty__title">Nothing needs you right now</h2>
      <p class="empty__text">Your other pull requests are in the lists on the left.</p>
    </template>
    <template v-else-if="props.state.kind === 'archive'">
      <h2 class="empty__title">The archive is empty</h2>
      <p class="empty__text">{{ archiveText }}</p>
    </template>
    <template v-else>
      <h2 class="empty__title">Nothing matches</h2>
      <PRismButton @click="emit('clear-search')">Clear the search</PRismButton>
    </template>
  </div>
</template>

<style scoped>
.empty {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  padding: 32px 20px;
  text-align: center;
}

.empty__title {
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
}

.empty__text {
  max-width: 360px;
  font-size: var(--fs-12);
  color: var(--text-faint);
  line-height: var(--lh-body);
}

.empty__progress-text {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.empty__bar {
  width: min(220px, 100%);
  height: 4px;
  border-radius: var(--r-pill);
  background: var(--bg-4);
  overflow: hidden;
}

.empty__bar i {
  display: block;
  height: 100%;
  border-radius: var(--r-pill);
  background: var(--accent);
  transition: width 0.2s ease-out;
}

@media (prefers-reduced-motion: reduce) {
  .empty__bar i {
    transition: none;
  }
}
</style>
