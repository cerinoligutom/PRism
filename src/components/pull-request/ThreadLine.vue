<script setup lang="ts">
import { computed } from "vue";
import { Check, CircleDot, MessageSquare } from "@lucide/vue";

import type { ThreadDetail } from "@/api/types";
import PRismAge from "@/components/ui/PRismAge.vue";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useRowHover } from "@/composables/useRowHover";
import { formatNumber } from "@/lib/format";
import { DELETED_ACCOUNT } from "@/lib/names";
import { threadLineInfo, threadStateText } from "@/lib/pullRequestAsks";
import { threadTip } from "@/lib/tips";
import LineChevron from "./LineChevron.vue";

const props = defineProps<{
  thread: ThreadDetail;
  now: number;
  expanded: boolean;
}>();

const emit = defineEmits<{ toggle: [] }>();

const { hovered, onMouseenter, onMouseleave } = useRowHover();
const info = computed(() => threadLineInfo(props.thread, props.now));
const isOpen = computed<boolean>(() => props.thread.state !== "resolved");
const stateText = computed<string>(() => threadStateText(props.thread));
const countText = computed<string>(
  () =>
    `${formatNumber(info.value.commentCount)} ${info.value.commentCount === 1 ? "comment" : "comments"}`,
);
const avatarLogin = computed<string>(() => info.value.author?.login ?? DELETED_ACCOUNT);
const lastAt = computed<number | null>(
  () => props.thread.comments[props.thread.comments.length - 1]?.at ?? null,
);
</script>

<template>
  <button
    type="button"
    class="thread-line"
    :aria-expanded="expanded"
    @mouseenter="onMouseenter"
    @mouseleave="onMouseleave"
    @click="emit('toggle')"
  >
    <PRismTooltip v-bind="threadTip(thread)" side="left" :disabled="!hovered" :as-child="true">
      <CircleDot v-if="isOpen" class="thread-line__icon thread-line__icon--open" aria-hidden="true" />
      <Check v-else class="thread-line__icon thread-line__icon--done" aria-hidden="true" />
    </PRismTooltip>
    <PRismAvatar
      :login="avatarLogin"
      :avatar-url="info.author?.avatar_url ?? null"
      size="sm"
      :tooltip="info.author?.login ?? null"
    />
    <span class="thread-line__text">
      <code><bdi>{{ info.pathLine }}</bdi></code>
      <span v-if="expanded" class="thread-line__state">{{ stateText }}</span>
      <span v-else-if="info.excerpt !== ''" class="thread-line__excerpt">{{ info.excerpt }}</span>
      <LineChevron :open="expanded" />
    </span>
    <span class="thread-line__side">
      <template v-if="thread.is_outdated">
        <span>Outdated</span>
        <span aria-hidden="true">&middot;</span>
      </template>
      <PRismTooltip :text="countText" :disabled="!hovered" :as-child="true">
        <span class="thread-line__count" role="img" :aria-label="countText">
          <MessageSquare class="icon icon--xs" aria-hidden="true" />{{ formatNumber(info.commentCount) }}
        </span>
      </PRismTooltip>
      <span aria-hidden="true">&middot;</span>
      <PRismAge
        v-if="isOpen && lastAt !== null"
        class="thread-line__time"
        :at="lastAt"
        :now="now"
        :active="true"
      />
      <span v-else class="thread-line__time">{{ info.time }}</span>
    </span>
  </button>
</template>

<style scoped>
.thread-line {
  display: grid;
  grid-template-columns: 14px 16px minmax(0, 1fr) auto;
  align-items: center;
  gap: 8px;
  width: 100%;
  height: 34px;
  padding: 0 12px;
  border: 0;
  background: none;
  font-size: var(--fs-12);
  color: var(--text);
  text-align: left;
  cursor: pointer;
}

.thread-line:hover,
.thread-line[aria-expanded="true"] {
  background: var(--bg-3);
}

.thread-line:focus-visible {
  outline-offset: -2px;
}

.thread-line__icon {
  display: block;
  width: 14px;
  height: 14px;
  stroke-width: 2.5;
}

.thread-line__icon--open {
  color: var(--thread-open);
}

.thread-line__icon--done {
  color: var(--success);
}

.thread-line__text {
  display: flex;
  align-items: baseline;
  gap: 8px;
  min-width: 0;
}

.thread-line__text code {
  flex: none;
  max-width: 60%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  direction: rtl;
  text-align: left;
  font: var(--fs-11) var(--font-mono);
  color: var(--text-mute);
}

.thread-line__text code bdi {
  direction: ltr;
  unicode-bidi: isolate;
}

.thread-line__excerpt {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.thread-line[aria-expanded="true"] .thread-line__text code {
  flex: 0 1 auto;
  max-width: none;
}

.thread-line__state {
  flex: none;
  color: var(--text-faint);
}

.thread-line__text .line-chevron {
  align-self: center;
  margin-left: -4px;
}

.thread-line__count {
  display: inline-flex;
  align-items: center;
  gap: 3px;
}

.thread-line__side {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  flex: none;
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  font-weight: 500;
  color: var(--text-faint);
  white-space: nowrap;
}
</style>
