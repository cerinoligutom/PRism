<script setup lang="ts">
import { computed } from "vue";

import type { ReviewerState } from "@/api/types";
import PRismCount from "@/components/ui/PRismCount.vue";
import PRismFace from "@/components/ui/PRismFace.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatNumber } from "@/lib/format";
import { approvalsCount, orderReviewers, reviewersLabel } from "@/lib/signals";
import ReviewersTip from "./ReviewersTip.vue";

const props = withDefaults(
  defineProps<{
    reviewers: readonly ReviewerState[];
    now: number;
    places?: 3 | 4;
    /** With the approvals out of everybody behind the faces. */
    counted?: boolean;
    active?: boolean;
  }>(),
  { places: 3, counted: true, active: false },
);

const ordered = computed(() => orderReviewers(props.reviewers));
const label = computed(() => reviewersLabel(props.reviewers));
const shown = computed(() =>
  ordered.value.length <= props.places ? ordered.value : ordered.value.slice(0, props.places - 1),
);
const more = computed(() =>
  ordered.value.length > props.places ? ordered.value.length - shown.value.length : null,
);
const many = computed(() => ordered.value.length > 2);
const count = computed(() => (props.counted ? approvalsCount(props.reviewers) : null));
const slimMore = computed(() => (ordered.value.length > 2 ? ordered.value.length - 1 : null));
</script>

<template>
  <PRismTooltip v-if="props.reviewers.length > 0" :disabled="!props.active" :as-child="true">
    <span class="faces" :class="{ 'faces--many': many }" role="img" :aria-label="label">
      <PRismFace
        v-for="(state, index) in shown"
        :key="`${state.reviewer.kind}:${state.reviewer.name}:${index}`"
        :state="state"
      />
      <b v-if="more !== null" class="faces__more">+{{ formatNumber(more) }}</b>
      <b v-if="slimMore !== null" class="faces__more faces__more--slim">+{{ formatNumber(slimMore) }}</b>
      <PRismCount v-if="count !== null" class="faces__count" :count="count" />
    </span>
    <template #content>
      <ReviewersTip :reviewers="props.reviewers" :now="props.now" />
    </template>
  </PRismTooltip>
  <span v-else class="faces faces--empty" role="img" aria-label="No reviewers" />
</template>

<style scoped>
.faces {
  display: flex;
  align-items: center;
  gap: var(--face-gap, 6px);
  width: 100%;
  height: 20px;
  min-width: 0;
}

.faces__more {
  margin-left: 2px;
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  font-weight: 500;
  line-height: 20px;
  color: var(--text-faint);
  white-space: nowrap;
}

.faces__more--slim {
  display: none;
}

.faces__count {
  margin-left: 4px;
}

@container list (width < 780px) {
  .faces {
    height: 18px;
    --face: 17px;
    --face-badge: 11px;
    --face-gap: 5px;
  }

  .faces__more {
    line-height: 18px;
  }

  .faces__count {
    display: none;
  }
}

@container list (width > 0px) {
  :root[data-density="compact"] .faces {
    --face: 17px;
    --face-badge: 11px;
    --face-gap: 5px;
  }
}

@container list (width < 460px) {
  .faces--many :deep(.face:nth-of-type(n + 2)),
  .faces--many .faces__more {
    display: none;
  }

  .faces--many .faces__more--slim {
    display: inline;
  }
}

@container list (width > 0px) and (width < 780px) {
  :root[data-density="compact"] .faces--many :deep(.face:nth-of-type(n + 2)),
  :root[data-density="compact"] .faces--many .faces__more {
    display: none;
  }

  :root[data-density="compact"] .faces--many .faces__more--slim {
    display: inline;
  }
}
</style>
