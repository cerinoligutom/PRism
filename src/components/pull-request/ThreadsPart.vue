<script setup lang="ts">
import { computed, ref } from "vue";

import type { ThreadDetail } from "@/api/types";
import { formatRelativeAgo } from "@/lib/format";
import PaneBlock from "./PaneBlock.vue";
import ThreadCard from "./ThreadCard.vue";
import ThreadLine from "./ThreadLine.vue";

const props = defineProps<{
  openThreads: readonly ThreadDetail[];
  resolvedThreads: readonly ThreadDetail[];
  now: number;
  newCommentIds: ReadonlySet<string>;
}>();

const expandedOpen = ref<ReadonlySet<string>>(new Set());
const expandedResolved = ref<ReadonlySet<string>>(new Set());

const oldestOpenText = computed<string | null>(() => {
  const openedAt = props.openThreads[0]?.comments[0]?.at;
  if (openedAt === undefined) return null;
  const ago = formatRelativeAgo(openedAt, props.now);
  return props.openThreads.length === 1 ? `Opened ${ago}` : `Oldest first, opened ${ago}`;
});

function toggleIn(set: ReadonlySet<string>, id: string): ReadonlySet<string> {
  const next = new Set(set);
  if (next.has(id)) next.delete(id);
  else next.add(id);
  return next;
}

function toggleOpen(id: string): void {
  expandedOpen.value = toggleIn(expandedOpen.value, id);
}

function toggleResolved(id: string): void {
  expandedResolved.value = toggleIn(expandedResolved.value, id);
}
</script>

<template>
  <div id="threads" data-jump-section="threads" class="threads-part">
    <PaneBlock
      v-if="openThreads.length > 0"
      heading-id="open-threads-title"
      label="Open threads"
      :count="openThreads.length"
    >
      <template #right>
        <span v-if="oldestOpenText !== null">{{ oldestOpenText }}</span>
      </template>
      <div class="threads-list">
        <div v-for="thread in openThreads" :key="thread.id" class="thread-item">
          <ThreadLine
            :thread="thread"
            :now="now"
            :expanded="expandedOpen.has(thread.id)"
            @toggle="toggleOpen(thread.id)"
          />
          <div v-if="expandedOpen.has(thread.id)" class="thread-item__card">
            <ThreadCard
              :thread="thread"
              :now="now"
              :new-comment-ids="newCommentIds"
            />
          </div>
        </div>
      </div>
    </PaneBlock>

    <PaneBlock
      v-if="resolvedThreads.length > 0"
      heading-id="resolved-threads-title"
      label="Resolved threads"
      :count="resolvedThreads.length"
      foldable
      :default-open="false"
    >
      <div class="threads-list">
        <div v-for="thread in resolvedThreads" :key="thread.id" class="thread-item">
          <ThreadLine
            :thread="thread"
            :now="now"
            :expanded="expandedResolved.has(thread.id)"
            @toggle="toggleResolved(thread.id)"
          />
          <div v-if="expandedResolved.has(thread.id)" class="thread-item__card">
            <ThreadCard
              :thread="thread"
              :now="now"
              :new-comment-ids="newCommentIds"
            />
          </div>
        </div>
      </div>
    </PaneBlock>
  </div>
</template>

<style scoped>
.threads-part {
  min-width: 0;
}

.threads-list {
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  overflow: hidden;
  background: var(--bg-2);
}

.thread-item + .thread-item,
.thread-item__card {
  border-top: 1px solid var(--border-1);
}
</style>
