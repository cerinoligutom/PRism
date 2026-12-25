<script setup lang="ts">
import { computed } from "vue";
import { Check } from "@lucide/vue";

import type { ActivityItem } from "@/api/types";
import AskMark from "@/components/ui/AskMark.vue";
import AskText from "@/components/ui/AskText.vue";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismTitle from "@/components/ui/PRismTitle.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useRowHover } from "@/composables/useRowHover";
import { askLine } from "@/lib/asks";
import { formatClock } from "@/lib/format";
import { keyText } from "@/lib/keys";
import { pullRequestName } from "@/lib/names";
import { askTip, DOT_TIP } from "@/lib/tips";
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

const { hovered, onMouseenter, onMouseleave } = useRowHover();
const line = computed(() =>
  askLine(props.item.ask, {
    baseBranch: props.item.base_branch,
    now: props.now,
  }),
);
const clock = computed(() => formatClock(props.item.ask.at));
const iso = computed(() => new Date(props.item.ask.at * 1000).toISOString());
const inRun = computed(() => !props.firstInRun || !props.lastInRun);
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
    @mouseenter="onMouseenter"
    @mouseleave="onMouseleave"
    @click="emit('open')"
  >
    <PRismTooltip
      v-bind="DOT_TIP"
      side="left"
      :disabled="!hovered || props.item.state !== 'new'"
      :as-child="true"
    >
      <span
        class="item__dot"
        :class="{ 'new-dot': props.item.state === 'new' }"
        aria-hidden="true"
      ></span>
    </PRismTooltip>
    <PRismTooltip
      v-bind="askTip(props.item.ask.kind, props.item.state)"
      side="left"
      :disabled="!hovered"
      :as-child="true"
    >
      <AskMark class="item__mark" :kind="props.item.ask.kind" :look="props.item.state" />
    </PRismTooltip>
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
          <AskText
            :segments="line.segments"
            :active="hovered"
            :muted="props.item.state === 'over'"
          />
        </span>
        <span v-if="props.item.state === 'over'" class="item__over">
          <Check class="icon icon--xs" aria-hidden="true" />
          No longer needs you
        </span>
      </div>
      <div v-if="props.lastInRun" class="item__pr">
        <b>{{ props.item.owner }}/{{ props.item.repo }}</b>
        <span class="item__number">#{{ props.item.number }}</span>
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
  padding: 9px calc(16px - var(--bar)) 9px 12px;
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
  outline-offset: -2px;
}

.item__dot {
  margin-top: 7px;
}

.item__mark {
  margin-top: 1px;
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

.item__ask {
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.item__pr {
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.item__pr b {
  font-weight: 500;
  color: var(--text-mute);
}

.item__number {
  margin-left: 4px;
  margin-right: 6px;
  font-family: var(--font-sans);
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
}

.item__time {
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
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

:root[data-density="compact"] .item {
  padding-block: 5px 6px;
}

:root[data-density="compact"] .item--in-run:not(.item--run-first) {
  padding-top: 0;
}

:root[data-density="compact"] .item--in-run:not(.item--run-last) {
  padding-bottom: 0;
}
</style>
