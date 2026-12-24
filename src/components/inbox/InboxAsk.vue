<script setup lang="ts">
import { computed, type Component } from "vue";
import {
  ArrowDownToLine,
  AtSign,
  CircleCheck,
  CircleX,
  Eye,
  Hand,
  Lock,
  MessageSquare,
  Pencil,
  Reply,
  TriangleAlert,
  Users,
} from "@lucide/vue";

import type { Ask } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { askLine, type AskIcon } from "@/lib/asks";
import { formatExactTime } from "@/lib/format";

const props = defineProps<{
  ask: Ask;
  baseBranch: string;
  now: number;
  /** Only the hovered or focused row mounts the path tooltip. */
  active: boolean;
}>();

const emit = defineEmits<{
  open: [askKey: string];
  "open-url": [url: string];
}>();

const ASK_ICONS: Record<AskIcon, Component> = {
  "at-sign": AtSign,
  reply: Reply,
  "message-square": MessageSquare,
  eye: Eye,
  pencil: Pencil,
  users: Users,
  hand: Hand,
  "circle-x": CircleX,
  "triangle-alert": TriangleAlert,
  "arrow-down-to-line": ArrowDownToLine,
  lock: Lock,
  "circle-check": CircleCheck,
};

const line = computed(() =>
  askLine(props.ask, { baseBranch: props.baseBranch, now: props.now }),
);

const icon = computed(() => ASK_ICONS[line.value.icon]);

const ariaLabel = computed<string>(() => {
  const prefix = props.ask.is_new ? "New: " : "";
  return `${prefix}${line.value.label}, ${line.value.time}`;
});

function onClick(event: MouseEvent): void {
  event.stopPropagation();
  if (event.metaKey || event.ctrlKey) {
    event.preventDefault();
    emit("open-url", props.ask.url);
    return;
  }
  emit("open", props.ask.key);
}

function onAuxClick(event: MouseEvent): void {
  event.stopPropagation();
  event.preventDefault();
  emit("open-url", props.ask.url);
}
</script>

<template>
  <button
    type="button"
    class="ask"
    :class="{
      'ask--new': props.ask.is_new,
      'ask--danger': line.tone === 'danger',
      'ask--ok': line.tone === 'success',
    }"
    :aria-label="ariaLabel"
    @click="onClick"
    @auxclick.middle="onAuxClick"
  >
    <component
      :is="icon"
      class="icon icon--sm ask__icon"
      aria-hidden="true"
    />
    <PRismAvatar
      v-if="line.person !== null"
      class="ask__avatar"
      :login="line.person.login"
      :avatar-url="line.person.avatar_url"
      size="sm"
      :tooltip="null"
    />
    <span class="ask__text">
      <template v-for="(segment, index) in line.segments" :key="index">
        <template v-if="index > 0">{{ " " }}</template>
        <b v-if="segment.kind === 'strong'">{{ segment.text }}</b>
        <PRismTooltip
          v-else-if="
            segment.kind === 'code' && segment.title !== undefined && props.active
          "
          :text="segment.title"
          :as-child="true"
        >
          <code class="ask__code">{{ segment.text }}</code>
        </PRismTooltip>
        <code v-else-if="segment.kind === 'code'" class="ask__code">{{ segment.text }}</code>
        <q v-else-if="segment.kind === 'quote'" class="ask__quote">{{ segment.text }}</q>
        <template v-else>{{ segment.text }}</template>
      </template>
    </span>
    <PRismTooltip
      v-if="props.active"
      :text="formatExactTime(props.ask.at)"
      :as-child="true"
    >
      <span class="ask__time">{{ line.time }}</span>
    </PRismTooltip>
    <span v-else class="ask__time">{{ line.time }}</span>
    <span v-if="line.countLabel !== null" class="ask__count">{{ line.countLabel }}</span>
  </button>
</template>

<style scoped>

.ask {
  display: flex;
  align-items: center;
  gap: 7px;
  height: 25px;
  margin-left: -6px;
  padding: 0 6px;
  border-radius: var(--r-2);
  min-width: 0;
  font-family: var(--font-sans);
  font-size: var(--fs-12);
  color: var(--text);
  text-align: left;
  background: none;
  border: 0;
  cursor: pointer;
}

.ask:hover {
  background: var(--bg-4);
}

.ask__icon {
  color: var(--text-faint);
}

.ask--new .ask__icon {
  color: var(--accent);
}

.ask--danger .ask__icon {
  color: var(--danger);
}

.ask--ok .ask__icon {
  color: var(--success);
}

.ask__avatar {
  flex: none;
}

.ask__text {
  flex: 0 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-faint);
}

.ask__text b {
  font-weight: 600;
  color: var(--text-strong);
}

.ask__code {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text-mute);
}

.ask__quote {
  color: var(--text);
  quotes: none;
  margin-left: 0.3em;
}

.ask__time {
  flex: none;
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  color: var(--text-faint);
}

.ask__count {
  flex: none;
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  color: var(--text-faint);
}

:root[data-density="compact"] .ask {
  height: 22px;
  font-size: var(--fs-12);
}
</style>
