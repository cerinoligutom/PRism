<script setup lang="ts">
import { Archive, ArchiveRestore, ExternalLink } from "@lucide/vue";

import type { PullRequestKey } from "@/api/types";
import PRismIconButton from "@/components/ui/PRismIconButton.vue";

const props = withDefaults(
  defineProps<{
    rowKey: PullRequestKey;
    url: string;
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
      label="Open on GitHub"
      size="sm"
      quiet
      class="row__action"
      @click="emit('open-url', props.url)"
    >
      <ExternalLink class="icon icon--sm" aria-hidden="true" />
    </PRismIconButton>
  </div>
</template>

<style scoped>
.row__actions {
  position: absolute;
  top: 8px;
  right: calc(
    16px - var(--bar) + var(--slot-threads) + var(--slot-reviewers) + var(--slot-checks) + 2 * var(--slot-gap) +
      10px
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
