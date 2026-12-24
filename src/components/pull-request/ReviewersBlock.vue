<script setup lang="ts">
import { computed } from "vue";

import type { ReviewerProgress, Row } from "@/api/types";
import PRismAge from "@/components/ui/PRismAge.vue";
import PRismFace from "@/components/ui/PRismFace.vue";
import { segmentsText } from "@/lib/asks";
import { formatShortTime } from "@/lib/format";
import { HIDDEN_REVIEWER } from "@/lib/names";
import { orderReviewers, reviewsWords } from "@/lib/signals";
import PaneBlock from "./PaneBlock.vue";

const props = defineProps<{
  reviewers: Row["reviewers"];
  now: number;
}>();

const PROGRESS: Record<ReviewerProgress, string> = {
  pending: "Asked",
  approved: "Approved",
  changes_requested: "Changes requested",
  commented: "Commented",
  dismissed: "Dismissed",
};

const ordered = computed(() => orderReviewers(props.reviewers));
const words = computed(() => segmentsText(reviewsWords(props.reviewers)));

function reviewerName(state: Row["reviewers"][number]): string {
  if (state.is_you) return "you";
  return state.reviewer.name || HIDDEN_REVIEWER;
}

function verdictTone(progress: ReviewerProgress): string | null {
  switch (progress) {
    case "approved":
      return "tone--go";
    case "changes_requested":
      return "tone--stop";
    case "commented":
      return "tone--review";
    default:
      return null;
  }
}
</script>

<template>
  <PaneBlock
    id="reviewers"
    data-jump-section="reviewers"
    heading-id="reviewers-title"
    label="Reviewers"
  >
    <template #right>{{ words }}</template>
    <div class="people">
      <div
        v-for="entry in ordered"
        :key="`${entry.reviewer.kind}:${entry.reviewer.name}:${entry.is_you}`"
        class="people__row"
      >
        <PRismFace :state="entry" />
        <span class="people__name">{{ reviewerName(entry) }}</span>
        <span class="people__state">
          <span class="people__word" :class="verdictTone(entry.progress)">{{ PROGRESS[entry.progress] }}</span>
          <PRismAge
            v-if="entry.progress === 'pending' && entry.at !== null"
            class="people__time"
            :at="entry.at"
            :now="now"
            :active="true"
          />
          <span v-else-if="entry.at !== null" class="people__time people__time--plain">{{ formatShortTime(entry.at, now) }}</span>
        </span>
      </div>
    </div>
  </PaneBlock>
</template>

<style scoped>
.people {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
  gap: 0 18px;
}

@container detail (width >= 859px) {
  .people {
    grid-template-columns: 1fr;
  }
}

.people__row {
  display: flex;
  align-items: center;
  gap: 10px;
  height: 28px;
  min-width: 0;
  font-size: var(--fs-12);
  color: var(--text);
}

.people__name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.people__state {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  margin-left: auto;
  flex: none;
  font-size: var(--fs-11);
  color: var(--text-mute);
  white-space: nowrap;
}

.people__time {
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
}

.people__time--plain {
  color: var(--text-faint);
}

.people__word {
  color: var(--tone-text, inherit);
}
</style>
