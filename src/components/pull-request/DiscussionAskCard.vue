<script setup lang="ts">
import { computed } from "vue";

import type {
  Ask,
  CommentDetail,
  PullRequestDetail,
  Row,
  StreamEntry,
} from "@/api/types";
import PRismAge from "@/components/ui/PRismAge.vue";
import PRismMarkdown from "@/components/ui/PRismMarkdown.vue";
import { askLine } from "@/lib/asks";
import { formatNumber, formatRelativeAgo } from "@/lib/format";
import { DELETED_ACCOUNT } from "@/lib/names";
import { isOld } from "@/lib/signals";
import {
  askEventText,
  askEventVerb,
  streamEntryForComment,
} from "@/lib/pullRequestAsks";
import AskCard from "./AskCard.vue";
import AskFoot from "./AskFoot.vue";
import CommentFrame from "./CommentFrame.vue";
import CommentItem from "./CommentItem.vue";
import ExpandableHtml from "./ExpandableHtml.vue";

const props = defineProps<{
  ask: Ask;
  detail: PullRequestDetail;
  row: Row;
  now: number;
  newCommentIds: ReadonlySet<string>;
}>();

const emit = defineEmits<{
  done: [askKey: string];
  jump: [section: "discussion"];
}>();

const stateText = computed<string>(() => askEventText(props.ask, props.now));
const askIcon = computed(() => askLine(props.ask, { now: props.now }).icon);
const askLook = computed<"new" | "seen">(() => (props.ask.is_new ? "new" : "seen"));
const askOld = computed<boolean>(() => isOld(props.ask.at, props.now));
const askVerb = computed<string>(() => askEventVerb(props.ask));
const entry = computed<StreamEntry | null>(() =>
  streamEntryForComment(props.detail.stream, props.ask.comment),
);
const comment = computed<CommentDetail | null>(() => entry.value?.comment ?? null);
const review = computed(() => (entry.value?.kind === "review" ? entry.value.review : null));
const descriptionAuthor = computed(() => props.row.author);
const descriptionLogin = computed<string>(() => descriptionAuthor.value?.login ?? DELETED_ACCOUNT);
const moreCount = computed<number>(() => (props.ask.count > 1 ? props.ask.count - 1 : 0));
const descriptionFallback = computed<string | null>(() =>
  props.detail.description.trim() === "" ? props.ask.excerpt : null,
);
const fallbackAuthor = computed<string>(() => props.ask.person?.login ?? DELETED_ACCOUNT);
</script>

<template>
  <AskCard
    class="thread"
    :icon="askIcon"
    :look="askLook"
    title="Discussion"
    aria-label="Discussion"
  >
    <template #side>
      <template v-if="askOld">{{ askVerb }} <PRismAge :at="ask.at" :now="now" ago :active="true" /></template>
      <template v-else>{{ stateText }}</template>
    </template>

    <CommentItem
      v-if="comment !== null"
      :comment="comment"
      :is-new="newCommentIds.has(comment.id)"
      :review="review"
      :now="now"
      clamp
      :data-seen-for="ask.key"
    />

    <CommentFrame
      v-else-if="ask.comment === null"
      :login="descriptionLogin"
      :avatar-url="descriptionAuthor?.avatar_url ?? null"
      :data-seen-for="ask.key"
    >
      <template #behind>
        <span>description</span>
      </template>
      <ExpandableHtml
        :html="detail.description"
        :url="row.url"
        :fallback="descriptionFallback"
        clamp
      />
    </CommentFrame>

    <CommentFrame
      v-else
      :login="fallbackAuthor"
      :avatar-url="ask.person?.avatar_url ?? null"
      :time="formatRelativeAgo(ask.at, now)"
      :is-new="ask.is_new"
      :data-seen-for="ask.key"
    >
      <PRismMarkdown :html="null" :url="ask.url" :fallback="ask.excerpt" />
    </CommentFrame>

    <AskFoot :url="ask.url" @done="emit('done', ask.key)">
      <button
        v-if="moreCount > 0"
        type="button"
        class="text-button discussion-more"
        @click="emit('jump', 'discussion')"
      >
        {{ formatNumber(moreCount) }} more in the discussion
      </button>
    </AskFoot>
  </AskCard>
</template>

<style scoped>
.discussion-more {
  color: var(--accent-strong);
}

.discussion-more:hover {
  color: var(--accent-strong);
}
</style>
