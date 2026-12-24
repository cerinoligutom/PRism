<script setup lang="ts">
import { computed, type Component } from "vue";
import {
  Check,
  CircleCheck,
  GitMerge,
  GitPullRequest,
  GitPullRequestClosed,
  GitPullRequestDraft,
  X,
} from "@lucide/vue";

import type { MarkKind } from "@/lib/signals";

const props = withDefaults(
  defineProps<{
    kind: MarkKind;
    size?: 16 | 14 | 12;
    label?: string;
  }>(),
  { size: 16 },
);

const ICONS: Record<Exclude<MarkKind, "conflicts">, Component> = {
  stop: X,
  go: Check,
  almost: CircleCheck,
  queued: GitMerge,
  merged: GitMerge,
  review: GitPullRequest,
  draft: GitPullRequestDraft,
  closed: GitPullRequestClosed,
};

const icon = computed<Component | null>(() =>
  props.kind === "conflicts" ? null : ICONS[props.kind],
);
</script>

<template>
  <span
    class="mark"
    :class="[`mark--${props.kind}`, `mark--${props.size}`]"
    :role="props.label !== undefined ? 'img' : undefined"
    :aria-label="props.label"
    :aria-hidden="props.label === undefined ? 'true' : undefined"
  >
    <svg
      v-if="icon === null"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <path
        fill="currentColor"
        d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"
      />
      <path stroke="var(--bg-1)" stroke-width="2.6" d="M12 9v4.4" />
      <path stroke="var(--bg-1)" stroke-width="2.6" d="M12 17.2h.01" />
    </svg>
    <component :is="icon" v-else aria-hidden="true" />
  </span>
</template>

<style scoped>
.mark {
  display: inline-grid;
  place-items: center;
  flex: none;
  width: 16px;
  height: 16px;
}

.mark svg {
  display: block;
  width: 16px;
  height: 16px;
}

/* A disc with its sign cut out. */
.mark--stop,
.mark--go {
  border-radius: 50%;
  color: var(--bg-1);
}

.mark--stop {
  background: var(--danger);
}

.mark--go {
  background: var(--success);
}

.mark--stop svg,
.mark--go svg {
  width: 11px;
  height: 11px;
  stroke-width: 4;
}

.mark--almost {
  color: var(--success);
}

.mark--almost svg {
  stroke-width: 2.25;
}

.mark--conflicts {
  color: var(--danger);
}

.mark--conflicts svg {
  width: 17px;
  height: 17px;
}

.mark--queued {
  color: var(--warning-mark);
}

.mark--merged {
  color: var(--merged);
}

.mark--queued svg,
.mark--merged svg {
  stroke-width: 2.5;
}

.mark--review,
.mark--draft,
.mark--closed {
  color: var(--neutral);
}

.mark--14 {
  width: 14px;
  height: 14px;
}

.mark--14 svg {
  width: 10px;
  height: 10px;
}

.mark--12 {
  width: 12px;
  height: 12px;
}

.mark--12 svg {
  width: 8px;
  height: 8px;
}
</style>
