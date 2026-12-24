<script setup lang="ts">
import { computed, ref } from "vue";
import { ChevronDown, ChevronRight } from "@lucide/vue";

import type { ThreadDetail } from "@/api/types";
import { formatRelativeAgo } from "@/lib/format";
import ThreadCard from "./ThreadCard.vue";
import ThreadLine from "./ThreadLine.vue";

const props = defineProps<{
  openThreads: readonly ThreadDetail[];
  resolvedThreads: readonly ThreadDetail[];
  oldestOpenAt: number | null;
  now: number;
  newCommentIds: ReadonlySet<string>;
}>();

const expandedOpen = ref<ReadonlySet<string>>(new Set());
const expandedResolved = ref<ReadonlySet<string>>(new Set());
const resolvedOpen = ref(false);

const oldestOpenText = computed<string | null>(() => {
  if (props.oldestOpenAt === null) return null;
  return `Oldest first, opened ${formatRelativeAgo(props.oldestOpenAt, props.now)}`;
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
    <section v-if="openThreads.length > 0" class="block" aria-labelledby="open-threads-title">
      <h3 id="open-threads-title" class="block__head">
        Open threads
        <span class="section__count">{{ openThreads.length }}</span>
        <span v-if="oldestOpenText !== null" class="right">{{ oldestOpenText }}</span>
      </h3>
      <div class="threads-list">
        <div v-for="(thread, index) in openThreads" :key="thread.id" class="thread-item">
          <ThreadLine
            :thread="thread"
            :now="now"
            :expanded="expandedOpen.has(thread.id)"
            :first="index === 0"
            :last="index === openThreads.length - 1"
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
    </section>

    <section v-if="resolvedThreads.length > 0" class="block" aria-labelledby="resolved-threads-title">
      <h3 id="resolved-threads-title" class="block__heading">
        <button
          type="button"
          class="block__head block__head--toggle"
          :aria-expanded="resolvedOpen"
          @click="resolvedOpen = !resolvedOpen"
        >
          <ChevronDown v-if="resolvedOpen" class="icon icon--sm" aria-hidden="true" />
          <ChevronRight v-else class="icon icon--sm" aria-hidden="true" />
          Resolved threads
          <span class="section__count">{{ resolvedThreads.length }}</span>
        </button>
      </h3>
      <div v-if="resolvedOpen" class="threads-list">
        <div v-for="(thread, index) in resolvedThreads" :key="thread.id" class="thread-item">
          <ThreadLine
            :thread="thread"
            :now="now"
            :expanded="expandedResolved.has(thread.id)"
            :first="index === 0"
            :last="index === resolvedThreads.length - 1"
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
    </section>
  </div>
</template>

<style scoped>
.icon {
  width: 16px;
  height: 16px;
  flex: none;
  stroke: currentColor;
  fill: none;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.icon--sm {
  width: 14px;
  height: 14px;
}

.threads-part {
  min-width: 0;
}

.block {
  margin-top: 22px;
}

.block__heading {
  margin: 0;
  font-size: inherit;
}

.block__head {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  margin: 0 0 9px;
  padding: 0;
  border: 0;
  background: none;
  font: 600 var(--fs-12) var(--font-sans);
  color: var(--text-strong);
  text-align: left;
}

.block__head--toggle {
  cursor: pointer;
}

.block__head--toggle .icon {
  color: var(--text-faint);
}

.block__head .section__count {
  font: 500 var(--fs-10)/1 var(--font-mono);
  color: var(--text-faint);
}

.block__head .right {
  margin-left: auto;
  font-weight: 400;
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.thread-item__card {
  margin-top: 8px;
}
</style>
