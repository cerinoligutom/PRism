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
import GhostButton from "./GhostButton.vue";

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
const fallbackTime = computed<string>(() => formatRelativeAgo(props.ask.at, props.now));
</script>

<template>
  <AskCard
    class="thread"
    :icon="askIcon"
    :look="askLook"
    aria-label="Discussion"
  >
    <template #title>
      <span class="thread__path thread__path--plain">Discussion</span>
    </template>
    <template #side>
      <span class="thread__state thread__state--ask">
        <template v-if="askOld">{{ askVerb }} <PRismAge :at="ask.at" :now="now" ago :active="true" /></template>
        <template v-else>{{ stateText }}</template>
      </span>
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
      :data-seen-for="ask.key"
    >
      <template #behind>
        <PRismAge v-if="askOld" :at="ask.at" :now="now" ago :active="true" />
        <span v-else class="comment__time">{{ fallbackTime }}</span>
        <span v-if="ask.is_new" class="new-tag">New</span>
      </template>
      <PRismMarkdown :html="null" :url="ask.url" :fallback="ask.excerpt" />
    </CommentFrame>

    <AskFoot :url="ask.url" @done="emit('done', ask.key)">
      <GhostButton
        v-if="moreCount > 0"
        @click="emit('jump', 'discussion')"
      >
        {{ formatNumber(moreCount) }} more in the discussion
      </GhostButton>
    </AskFoot>
  </AskCard>
</template>

<style scoped>
.comment__time {
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.new-tag {
  font-size: var(--fs-10);
  font-weight: 600;
  color: var(--accent-strong);
}
</style>
