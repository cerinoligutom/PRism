<script setup lang="ts">
import { computed, type Component } from "vue";
import { GitMerge, GitPullRequest, GitPullRequestClosed, GitPullRequestDraft } from "@lucide/vue";

import { STATE_INFO, type StateKind } from "@/lib/signals";

const props = withDefaults(
  defineProps<{
    kind: StateKind;
    /** `label` is filled and has the word in it. */
    look?: "icon" | "label";
  }>(),
  { look: "icon" },
);

/** GitHub's shapes. One in the merge queue has the shape of a merge there too. */
const ICONS: Record<StateKind, Component> = {
  open: GitPullRequest,
  draft: GitPullRequestDraft,
  queued: GitMerge,
  merged: GitMerge,
  closed: GitPullRequestClosed,
};

const info = computed(() => STATE_INFO[props.kind]);
</script>

<template>
  <span
    v-if="props.look === 'icon'"
    class="state"
    :class="`tone--${info.tone}`"
    role="img"
    :aria-label="info.word"
  >
    <component :is="ICONS[props.kind]" aria-hidden="true" />
  </span>
  <span v-else class="state state--label" :class="`tone--${info.tone}`">
    <component :is="ICONS[props.kind]" aria-hidden="true" />
    {{ info.word }}
  </span>
</template>

<style scoped>
.state {
  display: inline-grid;
  place-items: center;
  flex: none;
  width: 16px;
  height: 16px;
  color: var(--tone);
}

.state svg {
  display: block;
  width: 16px;
  height: 16px;
  stroke-width: 2.25;
}

.state--label {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  width: auto;
  height: 24px;
  padding: 0 10px 0 8px;
  border-radius: var(--r-pill);
  background: var(--tone-text);
  font-size: var(--fs-11);
  font-weight: 600;
  color: var(--tone-on);
  white-space: nowrap;
}

.state--label svg {
  width: 14px;
  height: 14px;
  stroke-width: 2.5;
}
</style>
