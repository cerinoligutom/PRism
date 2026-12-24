<script setup lang="ts">
import { computed } from "vue";
import { Check } from "@lucide/vue";

import type { ActivityItem } from "@/api/types";
import AskIcon from "@/components/ui/AskIcon.vue";
import AskText from "@/components/ui/AskText.vue";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismTitle from "@/components/ui/PRismTitle.vue";
import { askLine } from "@/lib/asks";
import { formatClock } from "@/lib/format";
import { keyText } from "@/lib/keys";
import { pullRequestName } from "@/lib/names";
import { plainTitle } from "@/lib/title";

const props = withDefaults(
  defineProps<{
    item: ActivityItem;
    now: number;
    open?: boolean;
    firstInRun?: boolean;
    lastInRun?: boolean;
  }>(),
  { open: false, firstInRun: true, lastInRun: true },
);

const emit = defineEmits<{
  open: [];
}>();

const line = computed(() =>
  askLine(props.item.ask, { now: props.now }),
);
const clock = computed(() => formatClock(props.item.ask.at));
const iso = computed(() => new Date(props.item.ask.at * 1000).toISOString());
const inRun = computed(() => !props.firstInRun || !props.lastInRun);
const toneClass = computed(() => {
  if (line.value.tone === "danger") return "item--danger";
  if (line.value.tone === "success") return "item--ok";
  return "";
});
const itemLabel = computed(() => {
  const state =
    props.item.state === "over"
      ? "No longer needs you"
      : props.item.state === "new"
        ? "New"
        : "Seen";
  return `${line.value.label}, ${pullRequestName(props.item)} ${plainTitle(props.item.title)}, ${state}`;
});
</script>

<template>
  <button
    type="button"
    class="item"
    :class="[
      `item--${props.item.state}`,
      toneClass,
      {
        'item--open': props.open,
        'item--in-run': inRun,
        'item--run-first': props.firstInRun,
        'item--run-last': props.lastInRun,
      },
    ]"
    :data-row-key="keyText(props.item.pull_request)"
    :data-row-url="props.item.ask.url"
    :data-row-ask="props.item.ask.key"
    data-row-title
    :aria-label="itemLabel"
    @click="emit('open')"
  >
    <span class="item__dot" aria-hidden="true"></span>
    <AskIcon :name="line.icon" class="item__icon" />
    <div class="item__body">
      <div class="item__line">
        <span v-if="line.person !== null" class="item__avatar">
          <PRismAvatar
            :login="line.person.login"
            :avatar-url="line.person.avatar_url"
            size="sm"
            :tooltip="null"
          />
        </span>
        <span class="item__ask">
          <AskText :segments="line.segments" :muted="props.item.state === 'over'" />
        </span>
        <span v-if="props.item.state === 'over'" class="item__over">
          <Check class="icon icon--xs" aria-hidden="true" />
          No longer needs you
        </span>
      </div>
      <div v-if="props.lastInRun" class="item__pr">
        <b>{{ props.item.owner }}/{{ props.item.repo }}</b>
        <span class="mono">#{{ props.item.number }}</span>
        <PRismTitle :title="props.item.title" />
      </div>
    </div>
    <time class="item__time" :datetime="iso">{{ clock }}</time>
  </button>
</template>

<style scoped>
.item {
  position: relative;
  display: grid;
  grid-template-columns: 8px 16px minmax(0, 1fr) auto;
  column-gap: 10px;
  width: 100%;
  padding: 9px 16px 9px 12px;
  border: 0;
  border-bottom: 1px solid var(--border-1);
  background: none;
  text-align: left;
  font-family: inherit;
  color: inherit;
  cursor: pointer;
}

.item:hover {
  background: var(--bg-2);
}

.item--open,
.item--open:hover {
  background: var(--bg-3);
}

.item--open::before {
  content: "";
  position: absolute;
  inset: 0 auto 0 0;
  width: 2px;
  background: var(--accent);
}

.item:focus-visible {
  outline: 2px solid var(--focus-ring);
  outline-offset: -2px;
}

.item__dot {
  width: 7px;
  height: 7px;
  margin-top: 7px;
  border-radius: 50%;
}

.item--new .item__dot {
  background: var(--accent);
}

.item__icon {
  margin-top: 3px;
  color: var(--text-faint);
}

.item--new .item__icon {
  color: var(--accent);
}

.item--danger .item__icon {
  color: var(--danger);
}

.item--ok .item__icon {
  color: var(--success);
}

.item--over .item__icon {
  color: var(--text-disabled);
}

.item__body {
  min-width: 0;
}

.item__line {
  display: flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
  font-size: var(--fs-12);
  line-height: 1.6;
  color: var(--text-faint);
  white-space: nowrap;
  overflow: hidden;
}

.item__avatar {
  display: inline-flex;
  flex: none;
}

.item__avatar :deep(.avatar) {
  width: 16px;
  height: 16px;
  font-size: 8px;
}

.item__ask {
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.item__pr {
  font-size: var(--fs-11);
  color: var(--text-faint);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.item__pr b {
  font-weight: 500;
  color: var(--text-mute);
}

.item__pr .mono {
  margin-left: 4px;
  margin-right: 6px;
  font-family: var(--font-mono);
  font-size: var(--fs-11);
}

.item__time {
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  line-height: 22px;
  color: var(--text-faint);
}

.item__over {
  display: inline-flex;
  align-items: center;
  flex: none;
  gap: 4px;
  white-space: nowrap;
}

.item--in-run .item__line {
  line-height: 20px;
}

.item--in-run .item__time {
  line-height: 20px;
}

.item--in-run:not(.item--run-first) {
  padding-top: 2px;
}

.item--in-run:not(.item--run-last) {
  padding-bottom: 2px;
  border-bottom: 0;
}
</style>
