<script setup lang="ts">
import { computed, ref } from "vue";

import type { CommentDetail, ReviewState } from "@/api/types";
import { formatRelativeAgo } from "@/lib/format";
import { DELETED_ACCOUNT } from "@/lib/names";
import { excerptFromHtml } from "@/lib/htmlText";
import { reviewLabel, reviewTone } from "@/lib/pullRequestAsks";
import CommentFrame from "./CommentFrame.vue";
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
const authorName = computed<string>(() => props.comment.author?.login ?? DELETED_ACCOUNT);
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
const showBody = computed<boolean>(() => hasBody.value && (!isBot.value || botOpen.value));
const botSnippet = computed<string>(() => {
  if (!isBot.value || botOpen.value) return "";
  return excerptFromHtml(props.comment.html ?? "", 120);
});
</script>

<template>
  <CommentFrame
    :login="authorName"
    :avatar-url="comment.author?.avatar_url ?? null"
    :head-button="isBot"
    :expanded="botOpen"
    :show-body="showBody"
    @toggle="botOpen = !botOpen"
  >
    <template #behind>
      <span class="comment__time">{{ timeText }}</span>
      <span v-if="reviewText !== null" :class="['comment__review', reviewClass]">{{ reviewText }}</span>
      <span v-if="isNew" class="new-tag">New</span>
      <span v-if="botSnippet !== ''" class="comment__snippet">{{ botSnippet }}</span>
    </template>
    <ExpandableHtml :html="comment.html" :url="comment.url" :clamp="clamp" />
  </CommentFrame>
</template>

<style scoped>
.comment__time {
  flex: none;
  font-variant-numeric: tabular-nums;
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
  color: var(--text-mute);
}

.c-draft {
  color: var(--text-faint);
}
</style>
