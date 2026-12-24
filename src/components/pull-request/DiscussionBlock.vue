<script setup lang="ts">
import { computed, ref } from "vue";
import { Bot } from "@lucide/vue";

import type { PullRequestDetail, Row } from "@/api/types";
import { formatRelativeAgo } from "@/lib/format";
import { DELETED_ACCOUNT } from "@/lib/names";
import { groupStreamEntries } from "@/lib/pullRequestStream";
import CommentFrame from "./CommentFrame.vue";
import CommentItem from "./CommentItem.vue";
import ExpandableHtml from "./ExpandableHtml.vue";
import LineChevron from "./LineChevron.vue";
import PaneBlock from "./PaneBlock.vue";

const props = defineProps<{
  detail: PullRequestDetail;
  row: Row;
  now: number;
  newCommentIds: ReadonlySet<string>;
}>();

const hasDescription = computed<boolean>(() => props.detail.description.trim() !== "");
const descriptionAuthor = computed(() => props.row.author);
const descriptionLogin = computed<string>(() => descriptionAuthor.value?.login ?? DELETED_ACCOUNT);
const streamRows = computed(() =>
  groupStreamEntries(props.detail.stream, props.newCommentIds),
);
const openGroups = ref<ReadonlySet<string>>(new Set());

function toggleGroup(key: string): void {
  const next = new Set(openGroups.value);
  if (next.has(key)) next.delete(key);
  else next.add(key);
  openGroups.value = next;
}
</script>

<template>
  <PaneBlock
    id="discussion"
    data-jump-section="discussion"
    heading-id="discussion-title"
    label="Discussion"
    :count="detail.stream.length > 0 ? detail.stream.length : null"
  >
    <article v-if="hasDescription" class="thread thread--description" aria-label="Description">
      <CommentFrame
        :login="descriptionLogin"
        :avatar-url="descriptionAuthor?.avatar_url ?? null"
      >
        <template #behind>
          <span>description</span>
        </template>
        <ExpandableHtml :html="detail.description" :url="row.url" clamp />
      </CommentFrame>
    </article>

    <article v-if="detail.stream.length > 0" class="thread thread--discussion" aria-label="Conversation">
      <template v-for="row in streamRows" :key="row.key">
        <CommentItem
          v-if="row.kind === 'entry'"
          :comment="row.entry.comment"
          :is-new="newCommentIds.has(row.entry.comment.id)"
          :review="row.entry.kind === 'review' ? row.entry.review : null"
          :now="now"
          clamp
        />
        <div v-else class="stream-group">
          <button
            type="button"
            class="stream-group__line"
            :aria-expanded="openGroups.has(row.key)"
            @click="toggleGroup(row.key)"
          >
            <Bot class="stream-group__icon" aria-hidden="true" />
            <span class="stream-group__text">
              <span class="stream-group__label">{{ row.label }}</span>
              <LineChevron :open="openGroups.has(row.key)" />
            </span>
            <time class="stream-group__time">{{ formatRelativeAgo(row.at, now) }}</time>
          </button>
          <template v-if="openGroups.has(row.key)">
            <CommentItem
              v-for="entry in row.entries"
              :key="entry.comment.id"
              :comment="entry.comment"
              :is-new="newCommentIds.has(entry.comment.id)"
              :review="entry.kind === 'review' ? entry.review : null"
              :now="now"
              clamp
            />
          </template>
        </div>
      </template>
    </article>
  </PaneBlock>
</template>

<style scoped>
.thread {
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  overflow: hidden;
  background: var(--bg-2);
}

.thread + .thread {
  margin-top: 10px;
}

.thread--discussion > :deep(* + *) {
  border-top: 1px solid var(--border-1);
}

.stream-group__line {
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr) auto;
  gap: 9px;
  align-items: center;
  width: 100%;
  padding: 9px 12px;
  border: 0;
  background: none;
  font: inherit;
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
  text-align: left;
  cursor: pointer;
}

.stream-group__line:focus-visible {
  outline-offset: -2px;
}

.stream-group__line:hover {
  color: var(--text-mute);
}

.stream-group__icon {
  width: 16px;
  height: 16px;
  justify-self: center;
  color: var(--text-faint);
}

.stream-group__text {
  display: flex;
  align-items: center;
  gap: 4px;
  min-width: 0;
}

.stream-group__label {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.stream-group__time {
  flex: none;
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.stream-group .comment:first-of-type {
  border-top: 1px solid var(--border-1);
}
</style>
