<script setup lang="ts">
import { computed, ref } from "vue";
import { Check, ExternalLink, FileCode } from "@lucide/vue";

import type { Ask, CommentDetail, ThreadDetail } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import {
  askEventText,
  splitThreadComments,
  threadStateText,
} from "@/lib/pullRequestAsks";
import CommentItem from "./CommentItem.vue";
import HunkView from "./HunkView.vue";
import { openExternal } from "./openExternal";

const props = withDefaults(
  defineProps<{
    thread: ThreadDetail;
    ask?: Ask | null;
    now: number;
    newCommentIds: ReadonlySet<string>;
    seenFor?: string | null;
  }>(),
  {
    ask: null,
    seenFor: null,
  },
);

const emit = defineEmits<{ done: [askKey: string] }>();

const middleOpen = ref(false);
const split = computed(() => splitThreadComments(props.thread.comments));
const pathLine = computed<string>(() =>
  props.thread.line === null ? props.thread.path : `${props.thread.path}:${props.thread.line}`,
);
const lastCommentId = computed<string | null>(() => {
  const last = props.thread.comments[props.thread.comments.length - 1];
  return last?.id ?? null;
});
const stateText = computed<string>(() =>
  props.ask === null ? threadStateText(props.thread) : askEventText(props.ask, props.now),
);

function isNew(comment: CommentDetail): boolean {
  return props.newCommentIds.has(comment.id);
}

function seenAttr(comment: CommentDetail): string | undefined {
  if (props.seenFor === null || comment.id !== lastCommentId.value) return undefined;
  return props.seenFor;
}

function reply(): void {
  openExternal(props.ask?.url ?? props.thread.url);
}
</script>

<template>
  <article
    class="thread"
    :class="{ 'thread--you': ask !== null }"
    :aria-label="pathLine"
  >
    <div class="thread__head">
      <FileCode class="icon icon--sm thread__icon" aria-hidden="true" />
      <span class="thread__path"><bdi>{{ pathLine }}</bdi></span>
      <span v-if="ask === null && thread.is_outdated" class="thread__outdated">Outdated</span>
      <span class="thread__state" :class="{ 'thread__state--ask': ask !== null }">{{ stateText }}</span>
    </div>
    <HunkView v-if="thread.hunk.trim() !== ''" :hunk="thread.hunk" :path="thread.path" />
    <div v-if="thread.comments.length > 0" class="thread__comments">
      <CommentItem
        v-for="comment in split.head"
        :key="comment.id"
        :comment="comment"
        :is-new="isNew(comment)"
        :now="now"
        :data-seen-for="seenAttr(comment)"
      />
      <template v-if="split.hiddenCount > 0">
        <button
          v-if="!middleOpen"
          type="button"
          class="thread__more"
          :aria-expanded="false"
          @click="middleOpen = true"
        >
          {{ split.hiddenCount }} more comments
        </button>
        <template v-else>
          <CommentItem
            v-for="comment in split.middle"
            :key="comment.id"
            :comment="comment"
            :is-new="isNew(comment)"
            :now="now"
            :data-seen-for="seenAttr(comment)"
          />
        </template>
      </template>
      <CommentItem
        v-for="comment in split.tail"
        :key="comment.id"
        :comment="comment"
        :is-new="isNew(comment)"
        :now="now"
        :data-seen-for="seenAttr(comment)"
      />
      <button
        v-if="split.hiddenCount > 0 && middleOpen"
        type="button"
        class="thread__more"
        :aria-expanded="true"
        @click="middleOpen = false"
      >
        Show fewer comments
      </button>
    </div>
    <div class="thread__foot">
      <PRismButton size="sm" @click="reply">
        Reply on GitHub
        <ExternalLink class="icon icon--xs" aria-hidden="true" />
      </PRismButton>
      <template v-if="ask !== null">
        <PRismButton variant="ghost" size="sm" @click="emit('done', ask.key)">
          <Check class="icon icon--xs" aria-hidden="true" />
          Done
        </PRismButton>
        <span class="hint">Done hides it until someone writes again</span>
      </template>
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
  border: 1px solid var(--border-2);
  border-radius: var(--r-3);
  overflow: hidden;
  background: var(--bg-2);
}

.thread--you {
  border-color: color-mix(in oklab, var(--accent) 55%, var(--border-2));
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
  direction: rtl;
  text-align: left;
}

.thread__path bdi {
  direction: ltr;
  unicode-bidi: isolate;
}

.thread__path--plain {
  font-family: inherit;
}

.thread__outdated {
  flex: none;
  font-size: var(--fs-10);
  color: var(--text-faint);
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

.thread__comments {
  min-width: 0;
}

.thread__more {
  display: block;
  width: 100%;
  padding: 7px 12px;
  border: 0;
  border-block: 1px solid var(--border-1);
  background: var(--bg-2);
  color: var(--text-mute);
  font: 500 var(--fs-11) var(--font-sans);
  text-align: left;
  cursor: pointer;
}

.thread__more:hover {
  background: var(--bg-3);
  color: var(--text);
}

.thread__foot {
  display: flex;
  gap: 6px;
  align-items: center;
  padding: 8px 10px;
  border-top: 1px solid var(--border-1);
  background: var(--bg-2);
}

.thread__foot .hint {
  margin-left: auto;
  font-size: var(--fs-10);
  color: var(--text-faint);
}
</style>
