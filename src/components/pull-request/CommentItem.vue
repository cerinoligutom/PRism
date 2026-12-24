<script setup lang="ts">
import { computed, ref } from "vue";

import type { CommentDetail, ReviewState } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import { formatRelativeAgo } from "@/lib/format";
import { excerptFromHtml } from "@/lib/htmlText";
import { reviewLabel, reviewTone } from "@/lib/pullRequestAsks";
import ExpandableHtml from "./ExpandableHtml.vue";

const props = withDefaults(
  defineProps<{
    comment: CommentDetail;
    isNew: boolean;
    review?: ReviewState | null;
    clamp?: boolean;
    now: number;
  }>(),
  {
    review: null,
    clamp: false,
  },
);

const botOpen = ref(false);
const isBot = computed<boolean>(() => props.comment.author?.is_bot === true);
const authorName = computed<string>(() => props.comment.author?.login ?? "A deleted account");
const avatarLogin = computed<string>(() => props.comment.author?.login ?? "unknown");
const timeText = computed<string>(() => formatRelativeAgo(props.comment.at, props.now));
const reviewText = computed<string | null>(() =>
  props.review === null ? null : reviewLabel(props.review),
);
const reviewClass = computed<string | null>(() => {
  if (props.review === null) return null;
  switch (reviewTone(props.review)) {
    case "approved":
      return "c-approved";
    case "changes":
      return "c-changes";
    case "open":
      return "c-open";
    default:
      return "c-draft";
  }
});
const hasBody = computed<boolean>(() => (props.comment.html ?? "").trim() !== "");
const botSnippet = computed<string>(() => {
  if (!isBot.value || botOpen.value) return "";
  return excerptFromHtml(props.comment.html ?? "", 120);
});
</script>

<template>
  <div class="comment">
    <PRismAvatar
      class="comment__avatar"
      :login="avatarLogin"
      :avatar-url="comment.author?.avatar_url ?? null"
      size="md"
      :tooltip="authorName"
    />
    <div class="comment__main">
      <button
        v-if="isBot"
        type="button"
        class="comment__head comment__head--bot"
        :aria-expanded="botOpen"
        @click="botOpen = !botOpen"
      >
        <b>{{ authorName }}</b>
        <span class="comment__time">{{ timeText }}</span>
        <span v-if="reviewText !== null" :class="['comment__review', reviewClass]">{{ reviewText }}</span>
        <span v-if="isNew" class="new-tag">New</span>
        <span v-if="botSnippet !== ''" class="comment__snippet">{{ botSnippet }}</span>
      </button>
      <div v-else class="comment__head">
        <b>{{ authorName }}</b>
        <span class="comment__time">{{ timeText }}</span>
        <span v-if="reviewText !== null" :class="['comment__review', reviewClass]">{{ reviewText }}</span>
        <span v-if="isNew" class="new-tag">New</span>
      </div>
      <div v-if="hasBody && (!isBot || botOpen)" class="comment__body">
        <ExpandableHtml :html="comment.html" :url="comment.url" :clamp="clamp" />
      </div>
    </div>
  </div>
</template>

<style scoped>
.comment {
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr);
  gap: 9px;
  padding: 11px 12px;
}

.comment + .comment {
  border-top: 1px solid var(--border-1);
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
  min-width: 0;
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.comment__head b {
  color: var(--text-strong);
  font-weight: 600;
}

.comment__head--bot {
  width: 100%;
  padding: 0;
  border: 0;
  background: none;
  font: inherit;
  font-size: var(--fs-11);
  text-align: left;
  cursor: pointer;
  overflow: hidden;
  white-space: nowrap;
}

.comment__head--bot:hover {
  color: var(--text-mute);
}

.comment__time {
  flex: none;
  white-space: nowrap;
}

.comment__snippet {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-mute);
}

.comment__review {
  flex: none;
  font-weight: 600;
}

.comment__body {
  margin-top: 2px;
  min-width: 0;
  font-size: var(--fs-12);
  line-height: var(--lh-body);
  color: var(--text);
}

.new-tag {
  flex: none;
  font-size: var(--fs-10);
  font-weight: 600;
  color: var(--accent-strong);
}

.c-approved {
  color: var(--success);
}

.c-changes {
  color: var(--danger);
}

.c-open {
  color: var(--info);
}

.c-draft {
  color: var(--text-faint);
}
</style>
