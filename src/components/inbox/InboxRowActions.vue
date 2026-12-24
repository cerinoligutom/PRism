<script setup lang="ts">
import { Archive, ArchiveRestore } from "@lucide/vue";

import type { PullRequestKey } from "@/api/types";
import GitHubIcon from "@/components/ui/GitHubIcon.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import UnravelIcon from "@/components/ui/UnravelIcon.vue";

const props = withDefaults(
  defineProps<{
    rowKey: PullRequestKey;
    url: string;
    unravel: string;
    archived?: boolean;
  }>(),
  { archived: false },
);

const emit = defineEmits<{
  "open-url": [url: string];
  archive: [key: PullRequestKey];
  "take-out": [key: PullRequestKey];
}>();
</script>

<template>
  <div class="row__actions" @click.stop @auxclick.middle.stop>
    <PRismTooltip text="Open on Unravel" :as-child="true">
      <button
        type="button"
        class="row__action"
        aria-label="Open on Unravel"
        @click="emit('open-url', props.unravel)"
      >
        <UnravelIcon class="icon icon--sm icon--filled" />
      </button>
    </PRismTooltip>
    <PRismTooltip text="Open on GitHub" :as-child="true">
      <button
        type="button"
        class="row__action"
        aria-label="Open on GitHub"
        @click="emit('open-url', props.url)"
      >
        <GitHubIcon class="icon icon--sm icon--filled" />
      </button>
    </PRismTooltip>
    <PRismTooltip v-if="props.archived" text="Take out of the archive" :as-child="true">
      <button
        type="button"
        class="row__action"
        aria-label="Take out of the archive"
        @click="emit('take-out', props.rowKey)"
      >
        <ArchiveRestore class="icon icon--sm" aria-hidden="true" />
      </button>
    </PRismTooltip>
    <PRismTooltip v-else text="Archive" :as-child="true">
      <button
        type="button"
        class="row__action"
        aria-label="Archive"
        @click="emit('archive', props.rowKey)"
      >
        <Archive class="icon icon--sm" aria-hidden="true" />
      </button>
    </PRismTooltip>
  </div>
</template>

<style scoped>
.row__actions {
  position: absolute;
  top: 7px;
  right: 16px;
  z-index: 1;
  display: flex;
  gap: 2px;
  padding: 2px;
  border-radius: var(--r-2);
  border: 1px solid var(--border-1);
  background: var(--bg-1);
  box-shadow: var(--shadow-1);
}

.row__action {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  padding: 0;
  border: 0;
  border-radius: var(--r-1);
  background: transparent;
  color: var(--text-faint);
  cursor: pointer;
}

.row__action:hover {
  background: var(--bg-3);
  color: var(--text);
}

.row__action:focus-visible {
  outline: 2px solid var(--focus-ring);
  outline-offset: 1px;
}

@container list (width < 780px) {
  .row__actions {
    height: 24px;
    padding: 0;
    border: 0;
    box-shadow: 0 0 0 1px var(--border-1), var(--shadow-1);
  }

  .row__action {
    height: 24px;
  }
}
</style>
