<script setup lang="ts">
import { computed, ref, type Component } from "vue";
import { FolderGit2, Users } from "@lucide/vue";

import type { Person, WorkStats } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import { durationText, formatNumber } from "@/lib/format";

type TableKind = "repositories" | "people";

interface TableConfig {
  readonly title: string;
  readonly icon: Component;
  readonly firstHead: string;
  readonly secondHead: string;
  readonly thirdHead: string;
  readonly empty: string;
}

const CONFIG: Record<TableKind, TableConfig> = {
  repositories: {
    title: "Repositories",
    icon: FolderGit2,
    firstHead: "Repository",
    secondHead: "Merged",
    thirdHead: "Reviewed",
    empty: "Nothing in this time",
  },
  people: {
    title: "People",
    icon: Users,
    firstHead: "Person",
    secondHead: "Reviewed yours",
    thirdHead: "You reviewed",
    empty: "Nobody else was involved in this time",
  },
};

const props = defineProps<{
  kind: TableKind;
  stats: WorkStats;
}>();

interface TableRow {
  readonly key: string;
  readonly label: string;
  readonly person: Person | null;
  readonly first: number;
  readonly second: number;
  readonly duration: string;
}

const config = computed(() => CONFIG[props.kind]);
const isRepositories = computed(() => props.kind === "repositories");
const limit = ref(6);

const rows = computed<TableRow[]>(() => {
  if (props.kind === "repositories") {
    return props.stats.repositories.map((repository) => ({
      key: `${repository.owner}/${repository.name}`,
      label: `${repository.owner}/${repository.name}`,
      person: null,
      first: repository.merged,
      second: repository.reviewed,
      duration: repository.merge_seconds === null ? "-" : durationText(repository.merge_seconds),
    }));
  }
  return props.stats.people.map((entry) => ({
    key: entry.person.login,
    label: entry.person.login,
    person: entry.person,
    first: entry.reviewed_yours,
    second: entry.you_reviewed,
    duration: "",
  }));
});

const maxNumber = computed(() =>
  rows.value.reduce(
    (highest, row) => Math.max(highest, row.first, row.second),
    0,
  ),
);
const digits = computed(() =>
  rows.value.reduce(
    (widest, row) =>
      Math.max(
        widest,
        formatNumber(row.first).length,
        formatNumber(row.second).length,
      ),
    1,
  ),
);

const visibleRows = computed(() => rows.value.slice(0, limit.value));
const hasMore = computed(() => rows.value.length > limit.value);
const expanded = computed(() => limit.value > 6);
const showMoreLabel = computed(
  () => `Show ${Math.min(8, rows.value.length - limit.value)} more`,
);

function shareOf(value: number): number {
  return maxNumber.value > 0 ? value / maxNumber.value : 0;
}

function showMore(): void {
  limit.value += 8;
}

function showFewer(): void {
  limit.value = 6;
}
</script>

<template>
  <section class="stats-table">
    <div class="stats-table__head">
      <component :is="config.icon" class="stats-table__icon" aria-hidden="true" />
      <span>{{ config.title }}</span>
    </div>

    <table class="stats-table__table" :style="{ '--digits': String(digits) }">
      <thead>
        <tr>
          <th scope="col">{{ config.firstHead }}</th>
          <th scope="col">{{ config.secondHead }}</th>
          <th scope="col">{{ config.thirdHead }}</th>
          <th v-if="isRepositories" scope="col" class="stats-table__right">
            Time to merge
          </th>
        </tr>
      </thead>
      <tbody>
        <tr v-if="rows.length === 0">
          <td :colspan="isRepositories ? 4 : 3" class="stats-table__empty">
            {{ config.empty }}
          </td>
        </tr>
        <tr v-for="row in visibleRows" :key="row.key">
          <td>
            <span v-if="row.person !== null" class="stats-table__who">
              <PRismAvatar
                :login="row.person.login"
                :avatar-url="row.person.avatar_url"
                size="sm"
              />
              <span class="stats-table__name">{{ row.label }}</span>
            </span>
            <span v-else class="stats-table__name">{{ row.label }}</span>
          </td>
          <td>
            <div
              class="stats-table__measure tone--merged"
              :class="{ 'stats-table__measure--none': row.first === 0 }"
              :style="{ '--share': shareOf(row.first) }"
            >
              <span class="stats-table__number">{{ formatNumber(row.first) }}</span>
              <i v-if="row.first > 0" class="stats-table__bar" />
            </div>
          </td>
          <td>
            <div
              class="stats-table__measure tone--review"
              :class="{ 'stats-table__measure--none': row.second === 0 }"
              :style="{ '--share': shareOf(row.second) }"
            >
              <span class="stats-table__number">{{ formatNumber(row.second) }}</span>
              <i v-if="row.second > 0" class="stats-table__bar" />
            </div>
          </td>
          <td v-if="isRepositories" class="stats-table__right stats-table__duration">
            {{ row.duration }}
          </td>
        </tr>
      </tbody>
    </table>

    <div v-if="rows.length > 6" class="stats-table__footer">
      <button v-if="hasMore" type="button" class="text-button" @click="showMore">
        {{ showMoreLabel }}
      </button>
      <button v-if="expanded" type="button" class="text-button" @click="showFewer">
        Show fewer
      </button>
    </div>
  </section>
</template>

<style scoped>
.stats-table {
  min-width: 0;
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  background: var(--bg-2);
  --surface: var(--bg-2);
}

.stats-table__head {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 40px;
  padding: 0 14px;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
}

.stats-table__icon {
  flex: none;
  width: 15px;
  height: 15px;
  stroke-width: 2.25;
  color: var(--text-faint);
}

.stats-table__table {
  width: 100%;
  table-layout: fixed;
  border-collapse: collapse;
  font-size: var(--fs-12);
  font-variant-numeric: tabular-nums;
}

.stats-table__table th {
  height: 26px;
  padding: 0 14px 0 0;
  font-size: var(--fs-10);
  font-weight: 500;
  text-align: left;
  color: var(--text-faint);
  border-bottom: 1px solid var(--border-1);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.stats-table__table td {
  height: 32px;
  padding: 0 14px 0 0;
  border-bottom: 1px solid var(--border-1);
  white-space: nowrap;
  color: var(--text);
}

.stats-table__table tr:last-child td {
  border-bottom: 0;
}

.stats-table__table th:first-child,
.stats-table__table td:first-child {
  padding-left: 14px;
  width: 37%;
}

/* The columns with bars get no width of their own: they share the rest equally, so that the bars in
   one can be compared with the bars in the other. */
.stats-table__table th.stats-table__right {
  width: 25%;
  text-align: right;
}

.stats-table__right {
  text-align: right;
}

.stats-table__name {
  display: block;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.stats-table__who {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.stats-table__who .stats-table__name {
  flex: 1 1 auto;
}

.stats-table__measure {
  display: grid;
  grid-template-columns: max(24px, calc(var(--digits) * 1ch)) minmax(0, 1fr);
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.stats-table__number {
  text-align: right;
  font-variant-numeric: tabular-nums;
}

.stats-table__measure--none .stats-table__number {
  color: var(--text-faint);
}

.stats-table__bar {
  display: block;
  height: 6px;
  width: calc(var(--share) * 100%);
  border-radius: 0 3px 3px 0;
  background: var(--tone);
}

.stats-table__duration {
  color: var(--text-mute);
}

.stats-table__table td.stats-table__empty {
  width: auto;
  height: 44px;
  padding: 0 14px;
  color: var(--text-faint);
}

.stats-table__footer {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 8px 14px 10px;
  border-top: 1px solid var(--border-1);
}
</style>
