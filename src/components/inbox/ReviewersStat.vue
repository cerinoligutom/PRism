<script setup lang="ts">
import { computed, type Component } from "vue";
import { Check, CircleMinus, MessageSquare, Users, X } from "@lucide/vue";

import type { ReviewerProgress, ReviewerState } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";

const props = withDefaults(
  defineProps<{
    reviewers: readonly ReviewerState[];
    /** Tooltips mount only while the row is hovered or focused. */
    active?: boolean;
  }>(),
  { active: false },
);

const PROGRESS_LABEL: Record<ReviewerProgress, string> = {
  pending: "asked",
  approved: "approved",
  changes_requested: "changes requested",
  commented: "commented",
  dismissed: "dismissed",
};

const PROGRESS_TOOLTIP: Record<ReviewerProgress, string> = {
  pending: "was asked",
  approved: "approved",
  changes_requested: "requested changes",
  commented: "commented",
  dismissed: "dismissed",
};

const PROGRESS_CLASS: Record<ReviewerProgress, string> = {
  pending: "pending",
  approved: "approved",
  changes_requested: "changes",
  commented: "commented",
  dismissed: "dismissed",
};

const visible = computed(() => props.reviewers.slice(0, 3));

function reviewerName(state: ReviewerState): string {
  if (state.reviewer.name.length > 0) return state.reviewer.name;
  return state.reviewer.kind === "team" ? "Team" : "Hidden reviewer";
}

function stateIcon(progress: ReviewerProgress): Component | null {
  switch (progress) {
    case "approved":
      return Check;
    case "changes_requested":
      return X;
    case "commented":
      return MessageSquare;
    case "dismissed":
      return CircleMinus;
    default:
      return null;
  }
}

const label = computed<string>(() => {
  if (props.reviewers.length === 0) return "No reviewers";
  const parts = props.reviewers.map(
    (state) => `${reviewerName(state)} ${PROGRESS_LABEL[state.progress]}`,
  );
  return `Reviewers: ${parts.join(", ")}`;
});

const tooltipText = computed<string>(() => {
  if (props.reviewers.length === 0) return "No reviewers";
  return props.reviewers
    .map((state) => `${reviewerName(state)} ${PROGRESS_TOOLTIP[state.progress]}`)
    .join("\n");
});
</script>

<template>
  <template v-if="props.reviewers.length === 0">
    <PRismTooltip v-if="props.active" :text="tooltipText" :as-child="true">
      <span class="none" role="img" aria-label="No reviewers">-</span>
    </PRismTooltip>
    <span v-else class="none" role="img" aria-label="No reviewers">-</span>
  </template>
  <template v-else>
    <PRismTooltip v-if="props.active" :text="tooltipText" :as-child="true">
      <span class="reviewers" role="img" :aria-label="label">
        <span
          v-for="state in visible"
          :key="`${state.reviewer.kind}:${state.reviewer.name}:${state.reviewer.avatar_url ?? ''}`"
          class="reviewer"
        >
          <span
            v-if="state.reviewer.kind === 'team'"
            class="avatar reviewer__team"
            aria-hidden="true"
          >
            <Users class="icon icon--xs" />
          </span>
          <PRismAvatar
            v-else
            :login="reviewerName(state)"
            :avatar-url="state.reviewer.avatar_url"
            size="md"
            :tooltip="null"
          />
          <span
            class="reviewer__state"
            :class="`reviewer__state--${PROGRESS_CLASS[state.progress]}`"
            aria-hidden="true"
          >
            <component
              :is="stateIcon(state.progress)"
              v-if="stateIcon(state.progress) !== null"
            />
          </span>
        </span>
        <span v-if="props.reviewers.length > visible.length" class="reviewers__more">
          +{{ props.reviewers.length - visible.length }}
        </span>
      </span>
    </PRismTooltip>
    <span v-else class="reviewers" role="img" :aria-label="label">
      <span
        v-for="state in visible"
        :key="`${state.reviewer.kind}:${state.reviewer.name}:${state.reviewer.avatar_url ?? ''}`"
        class="reviewer"
      >
        <span
          v-if="state.reviewer.kind === 'team'"
          class="avatar reviewer__team"
          aria-hidden="true"
        >
          <Users class="icon icon--xs" />
        </span>
        <PRismAvatar
          v-else
          :login="reviewerName(state)"
          :avatar-url="state.reviewer.avatar_url"
          size="md"
          :tooltip="null"
        />
        <span
          class="reviewer__state"
          :class="`reviewer__state--${PROGRESS_CLASS[state.progress]}`"
          aria-hidden="true"
        >
          <component
            :is="stateIcon(state.progress)"
            v-if="stateIcon(state.progress) !== null"
          />
        </span>
      </span>
      <span v-if="props.reviewers.length > visible.length" class="reviewers__more">
        +{{ props.reviewers.length - visible.length }}
      </span>
    </span>
  </template>
</template>

<style scoped>
.none {
  color: var(--text-disabled);
}

.reviewers {
  display: inline-flex;
  align-items: center;
}

.reviewer {
  position: relative;
  display: inline-flex;
}

.reviewer + .reviewer {
  margin-left: 4px;
}

.reviewer :deep(.avatar) {
  width: 20px;
  height: 20px;
  border: 1.5px solid var(--bg-1);
}

.reviewer__team {
  border-radius: var(--r-2);
  background: var(--bg-5);
  color: var(--text-mute);
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.reviewer__state {
  position: absolute;
  right: -3px;
  bottom: -3px;
  width: 11px;
  height: 11px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  background: var(--bg-5);
  color: var(--bg-1);
  border: 1.5px solid var(--bg-1);
  box-sizing: content-box;
}

.reviewer__state svg {
  width: 8px;
  height: 8px;
  stroke-width: 4;
}

.reviewer__state--approved {
  background: var(--success);
}

.reviewer__state--changes {
  background: var(--danger);
}

.reviewer__state--pending {
  background: var(--warning);
}

.reviewer__state--commented {
  background: var(--info);
}

.reviewer__state--dismissed {
  background: var(--bg-5);
  color: var(--text-mute);
}

.reviewers__more {
  margin-left: 5px;
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  line-height: 22px;
  color: var(--text-faint);
}
</style>
