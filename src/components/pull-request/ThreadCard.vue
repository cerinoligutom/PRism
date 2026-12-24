<script setup lang="ts">
import { computed, ref } from "vue";

import type { Ask, CommentDetail, ThreadDetail } from "@/api/types";
import PRismAge from "@/components/ui/PRismAge.vue";
import { askLine } from "@/lib/asks";
import { isOld } from "@/lib/signals";
import {
  askEventText,
  askEventVerb,
  splitThreadComments,
} from "@/lib/pullRequestAsks";
import AskCard from "./AskCard.vue";
import AskFoot from "./AskFoot.vue";
import CommentItem from "./CommentItem.vue";
import GhostButton from "./GhostButton.vue";
import HunkView from "./HunkView.vue";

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
  props.ask === null ? "" : askEventText(props.ask, props.now),
);
const askIcon = computed(() =>
  props.ask === null ? undefined : askLine(props.ask, { now: props.now }).icon,
);
const askLook = computed<"new" | "seen">(() =>
  props.ask?.is_new === true ? "new" : "seen",
);
const askOld = computed<boolean>(
  () => props.ask !== null && isOld(props.ask.at, props.now),
);
const askVerb = computed<string>(() =>
  props.ask === null ? "" : askEventVerb(props.ask),
);

function isNew(comment: CommentDetail): boolean {
  return props.newCommentIds.has(comment.id);
}

function seenAttr(comment: CommentDetail): string | undefined {
  if (props.seenFor === null || comment.id !== lastCommentId.value) return undefined;
  return props.seenFor;
}

function markDone(): void {
  if (props.ask !== null) emit("done", props.ask.key);
}
</script>

<template>
  <AskCard
    class="thread"
    :edge="ask !== null"
    :head="ask !== null"
    :icon="askIcon"
    :look="askLook"
    :aria-label="pathLine"
  >
    <template v-if="ask !== null" #title>
      <span class="thread__path"><bdi>{{ pathLine }}</bdi></span>
    </template>
    <template v-if="ask !== null" #side>
      <span class="thread__state thread__state--ask">
        <template v-if="askOld">{{ askVerb }} <PRismAge :at="ask.at" :now="now" ago :active="true" /></template>
        <template v-else>{{ stateText }}</template>
      </span>
    </template>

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
        <div v-if="!middleOpen" class="thread__more-row">
          <GhostButton :aria-expanded="false" @click="middleOpen = true">
            {{ split.hiddenCount }} more comments
          </GhostButton>
        </div>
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
      <div v-if="split.hiddenCount > 0 && middleOpen" class="thread__more-row">
        <GhostButton :aria-expanded="true" @click="middleOpen = false">
          Show fewer comments
        </GhostButton>
      </div>
    </div>
    <AskFoot
      :url="ask?.url ?? thread.url"
      :done="ask !== null"
      @done="markDone"
    />
  </AskCard>
</template>

<style scoped>
.thread__comments {
  min-width: 0;
}

.thread__more-row {
  padding: 4px 12px 4px 43px;
  border-block: 1px solid var(--border-1);
  background: var(--bg-2);
}
</style>
