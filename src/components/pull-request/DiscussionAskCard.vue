<script setup lang="ts">
import { computed } from "vue";
import { Check, ExternalLink, MessageSquare } from "@lucide/vue";

import type {
  Ask,
  CommentDetail,
  PullRequestDetail,
  Row,
  StreamEntry,
} from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import { formatRelativeAgo } from "@/lib/format";
import { askEventText, streamEntryForComment } from "@/lib/pullRequestAsks";
import CommentItem from "./CommentItem.vue";
import ExpandableHtml from "./ExpandableHtml.vue";
import PRismMarkdown from "@/components/ui/PRismMarkdown.vue";
import { openExternal } from "./openExternal";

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
const entry = computed<StreamEntry | null>(() =>
  streamEntryForComment(props.detail.stream, props.ask.comment),
);
const comment = computed<CommentDetail | null>(() => entry.value?.comment ?? null);
const review = computed(() => (entry.value?.kind === "review" ? entry.value.review : null));
const descriptionAuthor = computed(() => props.row.author);
const moreCount = computed<number>(() => (props.ask.count > 1 ? props.ask.count - 1 : 0));
const descriptionFallback = computed<string | null>(() =>
  props.detail.description.trim() === "" ? props.ask.excerpt : null,
);
const fallbackAuthor = computed<string>(() => props.ask.person?.login ?? "A deleted account");
const fallbackTime = computed<string>(() => formatRelativeAgo(props.ask.at, props.now));

function reply(): void {
  openExternal(props.ask.url);
}
</script>

<template>
  <article class="thread thread--you" aria-label="Discussion">
    <div class="thread__head">
      <MessageSquare class="icon icon--sm thread__icon" aria-hidden="true" />
      <span class="thread__path thread__path--plain">Discussion</span>
      <span class="thread__state thread__state--ask">{{ stateText }}</span>
    </div>

    <CommentItem
      v-if="comment !== null"
      :comment="comment"
      :is-new="newCommentIds.has(comment.id)"
      :review="review"
      :now="now"
      clamp
      :data-seen-for="ask.key"
    />

    <div v-else-if="ask.comment === null" class="comment comment--description" :data-seen-for="ask.key">
      <PRismAvatar
        class="comment__avatar"
        :login="descriptionAuthor?.login ?? 'unknown'"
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
          <ExpandableHtml
            :html="detail.description"
            :url="row.url"
            :fallback="descriptionFallback"
            clamp
          />
        </div>
      </div>
    </div>

    <div v-else class="comment" :data-seen-for="ask.key">
      <PRismAvatar
        class="comment__avatar"
        :login="ask.person?.login ?? 'unknown'"
        :avatar-url="ask.person?.avatar_url ?? null"
        size="md"
        :tooltip="fallbackAuthor"
      />
      <div class="comment__main">
        <div class="comment__head">
          <b>{{ fallbackAuthor }}</b>
          <span class="comment__time">{{ fallbackTime }}</span>
          <span v-if="ask.is_new" class="new-tag">New</span>
        </div>
        <div class="comment__body">
          <PRismMarkdown :html="null" :url="ask.url" :fallback="ask.excerpt" />
        </div>
      </div>
    </div>

    <div class="thread__foot">
      <PRismButton size="sm" @click="reply">
        Reply on GitHub
        <ExternalLink class="icon icon--xs" aria-hidden="true" />
      </PRismButton>
      <PRismButton variant="ghost" size="sm" @click="emit('done', ask.key)">
        <Check class="icon icon--xs" aria-hidden="true" />
        Done
      </PRismButton>
      <button
        v-if="moreCount > 0"
        type="button"
        class="thread__link"
        @click="emit('jump', 'discussion')"
      >
        {{ moreCount }} more in the discussion
      </button>
      <span class="hint">Done hides it until someone writes again</span>
    </div>
  </article>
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

.icon--xs {
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}

.thread {
  border: 1px solid color-mix(in oklab, var(--accent) 55%, var(--border-2));
  border-radius: var(--r-3);
  overflow: hidden;
  background: var(--bg-2);
}

.thread__head {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 34px;
  padding: 0 8px 0 11px;
  font-size: var(--fs-11);
  color: var(--text-mute);
  min-width: 0;
}

.thread__icon {
  color: var(--text-faint);
}

.thread__path {
  font: var(--fs-11) var(--font-mono);
  color: var(--text);
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.thread__path--plain {
  font-family: inherit;
}

.thread__state {
  margin-left: auto;
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: var(--fs-11);
}

.thread__state--ask {
  color: var(--accent-strong);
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

.comment__time {
  white-space: nowrap;
}

.comment__body {
  margin-top: 2px;
  min-width: 0;
  color: var(--text);
}

.new-tag {
  font-size: var(--fs-10);
  font-weight: 600;
  color: var(--accent-strong);
}

.thread__foot {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  align-items: center;
  padding: 8px 10px;
  border-top: 1px solid var(--border-1);
  background: var(--bg-2);
}

.thread__link {
  padding: 0;
  border: 0;
  background: none;
  color: var(--accent-strong);
  font: 500 var(--fs-11) var(--font-sans);
  cursor: pointer;
}

.thread__link:hover {
  text-decoration: underline;
}

.thread__foot .hint {
  margin-left: auto;
  font-size: var(--fs-10);
  color: var(--text-faint);
}
</style>
