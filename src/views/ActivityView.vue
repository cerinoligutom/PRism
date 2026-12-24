<script setup lang="ts">
import {
  computed,
  onBeforeUnmount,
  onMounted,
  ref,
  type Component,
} from "vue";
import {
  ArrowDownToLine,
  AtSign,
  Check,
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

import type { ActivityItem } from "@/api/types";
import PageWithPane from "@/components/shell/PageWithPane.vue";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismSegmented from "@/components/ui/PRismSegmented.vue";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import {
  activityEmptyText,
  activityItemKey,
  filterActivity,
  groupActivity,
  msUntilNextMidnight,
} from "@/lib/activity";
import { askLine, type AskIcon, type AskLine } from "@/lib/asks";
import { formatClock } from "@/lib/format";
import { useAccountsStore } from "@/stores/accounts";
import { useActivityStore } from "@/stores/activity";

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

interface ActivityRow {
  readonly key: string;
  readonly item: ActivityItem;
  readonly line: AskLine;
  readonly clock: string;
  readonly iso: string;
  readonly toneClass: string;
}

interface ActivityGroup {
  readonly key: string;
  readonly label: string;
  readonly rows: readonly ActivityRow[];
}

const accounts = useAccountsStore();
const activity = useActivityStore();
const { open } = useOpenPullRequest();

const now = ref(Math.floor(Date.now() / 1000));
const scrollEl = ref<HTMLElement | null>(null);
let midnightTimer: number | null = null;

const filterOptions = [
  { value: "all", label: "Everything" },
  { value: "needs_you", label: "Still needs you" },
];

const forAccount = computed(() =>
  filterActivity(activity.items, "all", accounts.selectedId),
);
const filtered = computed(() =>
  filterActivity(activity.items, activity.filter, accounts.selectedId),
);
const groups = computed<ActivityGroup[]>(() =>
  groupActivity(filtered.value, now.value).map((group) => ({
    key: group.key,
    label: group.label,
    rows: group.items.map((item) => {
      const line = askLine(item.ask, { now: now.value });
      return {
        key: activityItemKey(item),
        item,
        line,
        clock: formatClock(item.noticed_at),
        iso: new Date(item.noticed_at * 1000).toISOString(),
        toneClass:
          line.tone === "danger"
            ? "item--danger"
            : line.tone === "success"
              ? "item--ok"
              : "",
      };
    }),
  })),
);
const emptyText = computed(() => activityEmptyText(forAccount.value, filtered.value));
const hasNew = computed(() => filtered.value.some((item) => item.state === "new"));
const rowMap = computed<Map<string, ActivityRow>>(() => {
  const map = new Map<string, ActivityRow>();
  for (const group of groups.value) {
    for (const row of group.rows) map.set(row.key, row);
  }
  return map;
});

function onFilterChange(value: string): void {
  if (value === "all" || value === "needs_you") activity.setFilter(value);
}

function openItem(item: ActivityItem): void {
  if (item.state === "new") void activity.markSeen(item);
  void open(item.pull_request, item.ask.key);
}

function moveFocus(direction: 1 | -1): boolean {
  const container = scrollEl.value;
  if (container === null) return false;
  const buttons = Array.from(container.querySelectorAll<HTMLButtonElement>(".item"));
  if (buttons.length === 0) return false;
  const active = document.activeElement;
  const current = buttons.findIndex((button) => button === active);
  if (current === -1) {
    const next = direction === 1 ? 0 : buttons.length - 1;
    buttons[next]?.focus();
    return true;
  }
  const next = Math.min(buttons.length - 1, Math.max(0, current + direction));
  buttons[next]?.focus();
  return true;
}

function onKeydown(event: KeyboardEvent): void {
  if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) return;
  if (event.key === "Enter") {
    const target = event.target;
    if (target instanceof HTMLButtonElement && target.dataset.itemKey !== undefined) {
      const row = rowMap.value.get(target.dataset.itemKey);
      if (row !== undefined) {
        event.preventDefault();
        openItem(row.item);
      }
    }
    return;
  }
  if (event.key === "ArrowDown" || event.key === "j") {
    if (moveFocus(1)) event.preventDefault();
  } else if (event.key === "ArrowUp" || event.key === "k") {
    if (moveFocus(-1)) event.preventDefault();
  }
}

function scheduleMidnight(): void {
  if (typeof window === "undefined") return;
  midnightTimer = window.setTimeout(() => {
    now.value = Math.floor(Date.now() / 1000);
    scheduleMidnight();
  }, msUntilNextMidnight(Date.now()));
}

function itemLabel(row: ActivityRow): string {
  const item = row.item;
  const state =
    item.state === "over"
      ? "No longer needs you"
      : item.state === "new"
        ? "New"
        : "Seen";
  return `${row.line.label}, ${item.owner}/${item.repo} #${item.number} ${item.title}, ${state}`;
}

onMounted(() => {
  activity.start();
  scheduleMidnight();
});

onBeforeUnmount(() => {
  activity.stop();
  if (midnightTimer !== null) window.clearTimeout(midnightTimer);
  midnightTimer = null;
});
</script>

<template>
  <PageWithPane>
    <main class="list">
      <header class="list__head">
        <h1 class="list__title">Activity</h1>
        <span class="list__summary">What needed you, newest first</span>
        <div class="list__tools">
          <PRismSegmented
            :model-value="activity.filter"
            :options="filterOptions"
            aria-label="Activity filter"
            @update:model-value="onFilterChange"
          />
          <PRismButton
            v-if="hasNew"
            variant="ghost"
            @click="activity.markAllSeen()"
          >
            <Check class="icon icon--sm" aria-hidden="true" />
            Mark all as seen
          </PRismButton>
        </div>
      </header>

      <div
        ref="scrollEl"
        class="list__scroll scroll"
        @keydown="onKeydown"
      >
        <template v-if="activity.loaded && filtered.length === 0">
          <p class="activity-empty">{{ emptyText }}</p>
        </template>
        <section
          v-for="group in groups"
          :key="group.key"
          class="activity-day"
          :aria-label="group.label"
        >
          <div class="day">{{ group.label }}</div>
          <button
            v-for="row in group.rows"
            :key="row.key"
            type="button"
            class="item"
            :class="[
              `item--${row.item.state}`,
              row.toneClass,
            ]"
            :data-item-key="row.key"
            :aria-label="itemLabel(row)"
            @click="openItem(row.item)"
          >
            <span class="item__dot" aria-hidden="true"></span>
            <component
              :is="ASK_ICONS[row.line.icon]"
              class="icon"
              aria-hidden="true"
            />
            <div class="item__body">
              <div class="item__line">
                <span v-if="row.line.person !== null" class="item__avatar">
                  <PRismAvatar
                    :login="row.line.person.login"
                    :avatar-url="row.line.person.avatar_url"
                    size="sm"
                    tooltip=""
                  />
                </span>
                <span class="item__ask">
                  <template
                    v-for="(segment, segmentIndex) in row.line.segments"
                    :key="segmentIndex"
                  >
                    <template v-if="segmentIndex > 0">{{ " " }}</template>
                    <b v-if="segment.kind === 'strong'">{{ segment.text }}</b>
                    <code v-else-if="segment.kind === 'code'">{{ segment.text }}</code>
                    <q v-else-if="segment.kind === 'quote'">{{ segment.text }}</q>
                    <template v-else>{{ segment.text }}</template>
                  </template>
                </span>
              </div>
              <div class="item__pr">
                <b>{{ row.item.owner }}/{{ row.item.repo }}</b>
                <span class="mono">#{{ row.item.number }}</span>
                <span class="item__pr-title">{{ row.item.title }}</span>
                <span v-if="row.item.state === 'over'" class="item__over">
                  <Check class="icon icon--xs" aria-hidden="true" />
                  No longer needs you
                </span>
              </div>
            </div>
            <time class="item__time" :datetime="row.iso">{{ row.clock }}</time>
          </button>
        </section>
      </div>
    </main>
  </PageWithPane>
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

.list {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  background: var(--bg-1);
  container: list / inline-size;
}

.list__head {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 52px;
  padding: 0 16px 0 20px;
  border-bottom: 1px solid var(--border-1);
  flex: none;
}

.list__title {
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
  white-space: nowrap;
}

.list__summary {
  color: var(--text-faint);
  font-size: var(--fs-11);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.list__tools {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 6px;
}

.list__scroll {
  overflow: auto;
  flex: 1;
  min-height: 0;
  padding-bottom: 32px;
}

.activity-empty {
  padding: 24px 20px;
  font-size: var(--fs-12);
  color: var(--text-faint);
}

.day {
  position: sticky;
  top: 0;
  z-index: 2;
  height: 34px;
  display: flex;
  align-items: center;
  padding: 0 16px 0 20px;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
  background: color-mix(in oklab, var(--bg-2) 94%, transparent);
  backdrop-filter: blur(8px);
  border-bottom: 1px solid var(--border-1);
}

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

.item > .icon {
  margin-top: 3px;
  color: var(--text-faint);
}

.item--new > .icon {
  color: var(--accent);
}

.item--danger > .icon {
  color: var(--danger);
}

.item--ok > .icon {
  color: var(--success);
}

.item--over > .icon {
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
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.item__line b {
  font-weight: 600;
  color: var(--text-strong);
}

.item__line code {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text-mute);
}

.item__line q {
  color: var(--text);
  quotes: none;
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

.item--over .item__line b,
.item--over .item__line q,
.item--over .item__line code {
  color: var(--text-faint);
}

.item--over .item__line b {
  font-weight: 500;
}

.item__over {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  margin-left: 8px;
  vertical-align: bottom;
}
</style>
