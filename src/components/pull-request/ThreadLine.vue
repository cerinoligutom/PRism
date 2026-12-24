<script setup lang="ts">
import { computed } from "vue";
import { CircleCheck, CircleDot } from "@lucide/vue";

import type { ThreadDetail } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import { threadLineInfo } from "@/lib/pullRequestAsks";

const props = withDefaults(
  defineProps<{
    thread: ThreadDetail;
    now: number;
    expanded: boolean;
    first?: boolean;
    last?: boolean;
  }>(),
  {
    first: false,
    last: false,
  },
);

const emit = defineEmits<{ toggle: [] }>();

const info = computed(() => threadLineInfo(props.thread, props.now));
const isOpen = computed<boolean>(() => props.thread.state !== "resolved");
const avatarLogin = computed<string>(() => info.value.author?.login ?? "unknown");
</script>

<template>
  <button
    type="button"
    class="thread-line"
    :class="{
      'thread-line--first': first,
      'thread-line--last': last,
    }"
    :aria-expanded="expanded"
    @click="emit('toggle')"
  >
    <CircleDot v-if="isOpen" class="icon icon--sm c-open" aria-hidden="true" />
    <CircleCheck v-else class="icon icon--sm c-approved" aria-hidden="true" />
    <PRismAvatar
      class="thread-line__avatar"
      :login="avatarLogin"
      :avatar-url="info.author?.avatar_url ?? null"
      size="sm"
      :tooltip="info.author?.login ?? null"
    />
    <span class="thread-line__text">
      <code>{{ info.pathLine }}</code>
      <template v-if="info.excerpt !== ''">&ensp;<q>{{ info.excerpt }}</q></template>
    </span>
    <span class="thread-line__side">
      <span>{{ info.commentCount }}</span>
      <span aria-hidden="true">&middot;</span>
      <span>{{ info.time }}</span>
    </span>
  </button>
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

.c-open {
  color: var(--info);
}

.c-approved {
  color: var(--success);
}

.thread-line {
  display: grid;
  grid-template-columns: 14px 18px minmax(0, 1fr) auto;
  align-items: center;
  gap: 8px;
  width: 100%;
  height: 34px;
  padding: 0 10px;
  font-size: var(--fs-12);
  color: var(--text);
  border: 1px solid var(--border-1);
  border-bottom-width: 0;
  background: var(--bg-2);
  text-align: left;
  cursor: pointer;
}

.thread-line:hover {
  background: var(--bg-3);
}

.thread-line--first {
  border-radius: var(--r-3) var(--r-3) 0 0;
}

.thread-line--last {
  border-radius: 0 0 var(--r-3) var(--r-3);
  border-bottom-width: 1px;
}

.thread-line--first.thread-line--last {
  border-radius: var(--r-3);
}

.thread-line__avatar {
  width: 18px;
  height: 18px;
  font-size: var(--fs-9);
}

.thread-line__text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text);
}

.thread-line__text code {
  font: var(--fs-11) var(--font-mono);
  color: var(--text-mute);
}

.thread-line__text q {
  quotes: none;
  color: var(--text);
}

.thread-line__side {
  font: var(--fs-10) var(--font-mono);
  color: var(--text-faint);
  display: inline-flex;
  gap: 6px;
  align-items: center;
  white-space: nowrap;
}
</style>
