<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { Check } from "@lucide/vue";

import ActivityRow from "@/components/activity/ActivityRow.vue";
import ListPage from "@/components/shell/ListPage.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismSegmented from "@/components/ui/PRismSegmented.vue";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import type { ActivityItem } from "@/api/types";
import {
  activityEmptyText,
  activityItemKey,
  filterActivity,
  groupActivity,
  msUntilNextMidnight,
} from "@/lib/activity";
import { sameKey } from "@/lib/keys";
import { useAccountsStore } from "@/stores/accounts";
import { useActivityStore } from "@/stores/activity";

const accounts = useAccountsStore();
const activity = useActivityStore();
const { current, open } = useOpenPullRequest();

const now = ref(Math.floor(Date.now() / 1000));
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
const groups = computed(() => groupActivity(filtered.value, now.value));
const emptyText = computed(() => activityEmptyText(forAccount.value, filtered.value));
const hasNew = computed(() => filtered.value.some((item) => item.state === "new"));

function onFilterChange(value: string): void {
  if (value === "all" || value === "needs_you") activity.setFilter(value);
}

function openItem(item: ActivityItem): void {
  void open(item.pull_request, item.ask.key);
}

function isOpen(item: ActivityItem): boolean {
  const state = current.value;
  if (state === null || !sameKey(state.key, item.pull_request)) return false;
  return state.ask === null || state.ask === item.ask.key;
}

function scheduleMidnight(): void {
  if (typeof window === "undefined") return;
  midnightTimer = window.setTimeout(() => {
    now.value = Math.floor(Date.now() / 1000);
    scheduleMidnight();
  }, msUntilNextMidnight(Date.now()));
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
  <ListPage
    title="Activity"
    summary="What needed you, newest first"
    :empty="activity.loaded && filtered.length === 0"
  >
    <template #actions>
      <PRismSegmented
        :model-value="activity.filter"
        :options="filterOptions"
        aria-label="Activity filter"
        @update:model-value="onFilterChange"
      />
      <PRismButton v-if="hasNew" variant="ghost" @click="activity.markAllSeen()">
        <Check class="icon icon--sm" aria-hidden="true" />
        Mark all as seen
      </PRismButton>
    </template>

    <template #empty>
      <p class="activity-empty">{{ emptyText }}</p>
    </template>

    <section
      v-for="group in groups"
      :key="group.key"
      class="activity-day"
      :aria-label="group.label"
    >
      <div class="day">{{ group.label }}</div>
      <template v-for="run in group.runs" :key="run.key">
        <ActivityRow
          v-for="(item, index) in run.items"
          :key="activityItemKey(item)"
          :item="item"
          :now="now"
          :open="isOpen(item)"
          :first-in-run="index === 0"
          :last-in-run="index === run.items.length - 1"
          @open="openItem(item)"
        />
      </template>
    </section>
  </ListPage>
</template>

<style scoped>
.activity-empty {
  margin: 0;
  padding: 24px 20px;
  align-self: flex-start;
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
</style>
