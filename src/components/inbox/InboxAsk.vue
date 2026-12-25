<script setup lang="ts">
import { computed } from "vue";

import type { Ask } from "@/api/types";
import AskMark from "@/components/ui/AskMark.vue";
import AskText from "@/components/ui/AskText.vue";
import PRismAge from "@/components/ui/PRismAge.vue";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { askLine } from "@/lib/asks";
import { isOld } from "@/lib/signals";
import { askTip } from "@/lib/tips";

const props = defineProps<{
  ask: Ask;
  baseBranch: string;
  now: number;
  /** Only the hovered or focused row has its tooltips. */
  active: boolean;
}>();

const emit = defineEmits<{
  open: [askKey: string];
  "open-url": [url: string];
}>();

const line = computed(() =>
  askLine(props.ask, { baseBranch: props.baseBranch, now: props.now }),
);

const look = computed(() => (props.ask.is_new ? "new" : "seen"));

const ariaLabel = computed<string>(() => {
  const prefix = props.ask.is_new ? "New: " : "";
  const suffix = isOld(props.ask.at, props.now) ? ", more than a week" : "";
  return `${prefix}${line.value.label}, ${line.value.time}${suffix}`;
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
    :class="{ 'ask--new': props.ask.is_new }"
    :aria-label="ariaLabel"
    @click="onClick"
    @auxclick.middle="onAuxClick"
  >
    <PRismTooltip
      v-bind="askTip(props.ask.kind, look)"
      side="left"
      :disabled="!props.active"
      :as-child="true"
    >
      <AskMark class="ask__mark" :kind="props.ask.kind" :look="look" />
    </PRismTooltip>
    <PRismAvatar
      v-if="line.person !== null"
      class="ask__avatar"
      :login="line.person.login"
      :avatar-url="line.person.avatar_url"
      size="sm"
      :tooltip="null"
    />
    <AskText class="ask__text" :segments="line.segments" :active="props.active" />
    <span v-if="line.countLabel !== null" class="ask__count">{{ line.countLabel }}</span>
    <PRismAge
      class="ask__time"
      :at="props.ask.at"
      :now="props.now"
      :active="props.active"
    />
  </button>
</template>

<style scoped>
.ask {
  display: flex;
  align-items: center;
  gap: 7px;
  height: 25px;
  margin-left: -6px;
  margin-right: -6px;
  padding: 0 6px;
  border-radius: var(--r-2);
  min-width: 0;
  font-family: var(--font-sans);
  font-size: var(--fs-12);
  color: var(--text-faint);
  text-align: left;
  background: none;
  border: 0;
  cursor: pointer;
}

.ask:hover {
  background: var(--bg-4);
}

.ask:focus-visible {
  outline-offset: -2px;
}

.ask__mark {
  margin-left: -1px;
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

.ask__time {
  flex: none;
  font-size: var(--fs-10);
}

.ask__count {
  flex: none;
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
}

:root[data-density="compact"] .ask {
  height: 22px;
  font-size: var(--fs-12);
}
</style>
