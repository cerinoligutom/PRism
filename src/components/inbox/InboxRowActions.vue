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
      v-if="props.archived"
      label="Take out of the archive"
      size="sm"
      quiet
      class="row__action"
      @click="emit('take-out', props.rowKey)"
    >
      <ArchiveRestore class="icon icon--sm" aria-hidden="true" />
    </PRismIconButton>
    <PRismIconButton
      v-else
      label="Archive"
      size="sm"
      quiet
      class="row__action"
      @click="emit('archive', props.rowKey)"
    >
      <Archive class="icon icon--sm" aria-hidden="true" />
    </PRismIconButton>
    <PRismIconButton
      label="Open on Unravel"
      size="sm"
      quiet
      class="row__action"
      @click="emit('open-url', props.unravel)"
    >
      <UnravelIcon class="icon icon--sm icon--filled" />
    </PRismIconButton>
    <PRismIconButton
      label="Open on GitHub"
      size="sm"
      quiet
      class="row__action"
      @click="emit('open-url', props.url)"
    >
      <GitHubIcon class="icon icon--sm icon--filled" />
    </PRismIconButton>
  </div>
</template>

<style scoped>
.row__actions {
  position: absolute;
  top: 8px;
  right: calc(
    16px - var(--bar) + var(--slot-threads) + var(--slot-reviewers) + var(--slot-checks) + var(--slot-status) +
      4 * var(--slot-gap)
  );
  z-index: 1;
  display: flex;
  gap: 2px;
  height: 24px;
}

@container list (width < 780px) {
  .row__actions {
    right: calc(16px - var(--bar));
  }
}

:root[data-density="compact"] .row__actions {
  top: 3px;
  margin-right: -4px;
  padding: 0 4px 0 24px;
  background: linear-gradient(to right, transparent, var(--surface) 20px);
}

@container list (width < 780px) {
  :root[data-density="compact"] .row__actions {
    right: calc(
      16px - var(--bar) + var(--slot-threads) + var(--slot-reviewers) + var(--slot-checks) + 3 * var(--slot-gap)
    );
  }
}
</style>
