<script setup lang="ts">
import { computed } from "vue";

import type { ReviewerState } from "@/api/types";
import PRismFace from "@/components/ui/PRismFace.vue";
import { formatRelativeAgo } from "@/lib/format";
import { orderReviewers, reviewerSentence } from "@/lib/signals";

const props = defineProps<{
  reviewers: readonly ReviewerState[];
  now: number;
}>();

const ordered = computed(() => orderReviewers(props.reviewers));

function sentence(state: ReviewerState): string {
  const plain = reviewerSentence(state);
  const capitalise = state.is_you || state.reviewer.name === "";
  const head = capitalise ? `${plain.slice(0, 1).toUpperCase()}${plain.slice(1)}` : plain;
  if (state.at === null) return head;
  const ago = formatRelativeAgo(state.at, props.now).replace(/ /g, "\u00a0");
  return `${head} ${ago}`;
}
</script>

<template>
  <div class="tip-grid">
    <template v-for="(state, index) in ordered" :key="`${state.reviewer.kind}:${state.reviewer.name}:${index}`">
      <span class="tip-grid__sign" aria-hidden="true">
        <PRismFace :state="state" />
      </span>
      <span class="tip-grid__text">{{ sentence(state) }}</span>
    </template>
  </div>
</template>

<style scoped>
.tip-grid {
  display: grid;
  grid-template-columns: 27px minmax(0, 1fr);
  align-items: center;
  row-gap: 3px;
  white-space: normal;
  --face: 16px;
  --face-badge: 11px;
  --face-ring: 2px;
  --surface: var(--bg-3);
}

.tip-grid__sign {
  display: inline-flex;
  align-items: center;
  height: 18px;
}

.tip-grid__text {
  font-size: var(--fs-12);
  line-height: 1.5;
  color: var(--text);
}
</style>
