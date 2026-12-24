<script setup lang="ts">
import { computed } from "vue";

import type { PullRequestDetail, Row } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import CommentItem from "./CommentItem.vue";
import ExpandableHtml from "./ExpandableHtml.vue";

const props = defineProps<{
  detail: PullRequestDetail;
  row: Row;
  now: number;
  newCommentIds: ReadonlySet<string>;
}>();

const hasDescription = computed<boolean>(() => props.detail.description.trim() !== "");
const descriptionAuthor = computed(() => props.row.author);
const descriptionLogin = computed<string>(() => descriptionAuthor.value?.login ?? "unknown");
</script>

<template>
  <section id="discussion" data-jump-section="discussion" class="block" aria-labelledby="discussion-title">
    <h3 id="discussion-title" class="block__head">
      Discussion
      <span v-if="detail.stream.length > 0" class="section__count">{{ detail.stream.length }}</span>
    </h3>

    <article v-if="hasDescription" class="thread thread--description" aria-label="Description">
      <div class="comment comment--description">
        <PRismAvatar
          class="comment__avatar"
          :login="descriptionLogin"
          :avatar-url="descriptionAuthor?.avatar_url ?? null"
          size="md"
          :tooltip="descriptionAuthor?.login ?? 'Description'"
        />
        <div class="comment__main">
          <div class="comment__head">
            <b>{{ descriptionAuthor?.login ?? "The author" }}</b>
            <span>description</span>
          </div>
          <div class="comment__body">
            <ExpandableHtml :html="detail.description" :url="row.url" clamp />
          </div>
        </div>
      </div>
    </article>

    <article v-if="detail.stream.length > 0" class="thread thread--discussion" aria-label="Conversation">
      <CommentItem
        v-for="entry in detail.stream"
        :key="entry.comment.id"
        :comment="entry.comment"
        :is-new="newCommentIds.has(entry.comment.id)"
        :review="entry.kind === 'review' ? entry.review : null"
        :now="now"
        clamp
      />
    </article>
  </section>
</template>

<style scoped>
.block {
  margin-top: 22px;
  min-width: 0;
}

.block__head {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0 0 9px;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
}

.block__head .section__count {
  font: 500 var(--fs-10)/1 var(--font-mono);
  color: var(--text-faint);
}

.thread {
  border: 1px solid var(--border-2);
  border-radius: var(--r-3);
  overflow: hidden;
  background: var(--bg-2);
}

.thread + .thread {
  margin-top: 10px;
}

.comment {
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr);
  gap: 9px;
  padding: 11px 12px;
}

.comment__avatar {
  width: 22px;
  height: 22px;
  font-size: var(--fs-9);
}

.comment__main {
  min-width: 0;
}

.comment__head {
  display: flex;
  align-items: center;
  gap: 7px;
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.comment__head b {
  color: var(--text-strong);
  font-weight: 600;
}

.comment__body {
  margin-top: 2px;
  min-width: 0;
  color: var(--text);
}
</style>
