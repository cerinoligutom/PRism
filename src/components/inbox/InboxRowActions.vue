<script setup lang="ts">
import { Archive, ArchiveRestore } from "@lucide/vue";

import type { PullRequestKey } from "@/api/types";
import GitHubIcon from "@/components/ui/GitHubIcon.vue";
import PRismIconButton from "@/components/ui/PRismIconButton.vue";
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
    <PRismIconButton
      label="Open on Unravel"
      size="sm"
      class="row__action"
      @click="emit('open-url', props.unravel)"
    >
      <UnravelIcon class="icon icon--sm icon--filled" />
    </PRismIconButton>
    <PRismIconButton
      label="Open on GitHub"
      size="sm"
      class="row__action"
      @click="emit('open-url', props.url)"
    >
      <GitHubIcon class="icon icon--sm icon--filled" />
    </PRismIconButton>
    <PRismIconButton
      v-if="props.archived"
      label="Take out of the archive"
      size="sm"
      class="row__action"
      @click="emit('take-out', props.rowKey)"
    >
      <ArchiveRestore class="icon icon--sm" aria-hidden="true" />
    </PRismIconButton>
    <PRismIconButton
      v-else
      label="Archive"
      size="sm"
      class="row__action"
      @click="emit('archive', props.rowKey)"
    >
      <Archive class="icon icon--sm" aria-hidden="true" />
    </PRismIconButton>
  </div>
</template>

<style scoped>
.row__actions {
  position: absolute;
  top: 6px;
  right: calc(
    16px + var(--slot-threads) + var(--slot-reviewers) + var(--slot-checks) + var(--slot-status) +
      4 * var(--slot-gap)
  );
  z-index: 1;
  display: flex;
  gap: 2px;
  padding: 1px;
  border-radius: var(--r-2);
  border: 1px solid var(--border-1);
  background: var(--bg-1);
  box-shadow: var(--shadow-1);
}

.row__actions :deep(.row__action.btn-ghost) {
  border-radius: var(--r-1);
  color: var(--text-faint);
}

.row__actions :deep(.row__action.btn-ghost:hover:not(:disabled)) {
  background: var(--bg-3);
  color: var(--text);
}

@container list (width < 780px) {
  .row__actions {
    top: 7px;
    right: 16px;
    padding: 0;
    border: 0;
    box-shadow: 0 0 0 1px var(--border-1), var(--shadow-1);
  }
}

:root[data-density="compact"] .row__actions {
  top: 1px;
}

@container list (width < 780px) {
  :root[data-density="compact"] .row__actions {
    top: 3px;
    right: calc(
      16px + var(--slot-threads) + var(--slot-reviewers) + var(--slot-checks) + 3 * var(--slot-gap)
    );
  }
}
</style>
