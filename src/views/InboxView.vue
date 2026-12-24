<script setup lang="ts">
import { computed } from "vue";

import type { PullRequestKey, Row } from "@/api/types";
import ListBanners from "@/components/shell/ListBanners.vue";
import PageWithPane from "@/components/shell/PageWithPane.vue";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { keyText, sameKey } from "@/lib/keys";
import { groupSections, summariseInbox } from "@/lib/sections";
import { useAccountsStore } from "@/stores/accounts";
import { useInboxStore } from "@/stores/inbox";
import { useSettingsStore } from "@/stores/settings";

const inbox = useInboxStore();
const accounts = useAccountsStore();
const settings = useSettingsStore();
const { current, open } = useOpenPullRequest();

const rows = computed(() => accounts.filterRows(inbox.rows));
const summary = computed(() => summariseInbox(rows.value));
const groups = computed(() =>
  groupSections(rows.value, settings.settings.sections).filter(
    (group) => group.rows.length > 0,
  ),
);

function newCount(rowList: readonly Row[]): number {
  return rowList.filter((row) => row.is_new).length;
}

function openRowAt(key: PullRequestKey): void {
  void open(key);
}
</script>

<template>
  <PageWithPane>
    <main class="list">
      <header class="list__head">
        <h1 class="list__title">Inbox</h1>
        <span class="list__summary">{{ summary.text }}</span>
      </header>
      <ListBanners />

      <div class="list__scroll scroll">
        <section
          v-for="group in groups"
          :key="group.section"
          class="section"
          :aria-labelledby="`section-${group.section}`"
        >
          <header class="section__head">
            <h2 :id="`section-${group.section}`" class="section__title">
              <span class="section__toggle">{{ group.name }}</span>
              <span class="section__count">{{ group.rows.length }}</span>
              <span
                v-if="newCount(group.rows) > 0"
                class="section__new"
              >
                {{ newCount(group.rows) }} new
              </span>
            </h2>
          </header>
          <ul class="section__rows">
            <li
              v-for="row in group.rows"
              :key="keyText(row.key)"
              class="inbox-row"
              :class="{
                'inbox-row--open':
                  current !== null && sameKey(row.key, current.key),
              }"
            >
              <button
                type="button"
                class="inbox-row__title"
                @click="openRowAt(row.key)"
              >
                {{ row.title }}
              </button>
            </li>
          </ul>
        </section>
      </div>
    </main>
  </PageWithPane>
</template>

<style scoped>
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

.list__scroll {
  overflow: auto;
  flex: 1;
  min-height: 0;
  padding-bottom: 32px;
}

.section__head {
  position: sticky;
  top: 0;
  z-index: 2;
  display: flex;
  align-items: center;
  height: 34px;
  padding: 0 16px 0 12px;
  background: color-mix(in oklab, var(--bg-2) 94%, transparent);
  backdrop-filter: blur(8px);
  border-bottom: 1px solid var(--border-1);
  border-top: 1px solid var(--border-1);
  margin-top: -1px;
}

.section__title {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
  margin: 0;
}

.section__count {
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  font-weight: 500;
  line-height: 1;
  color: var(--text-faint);
}

.section__new {
  font-size: var(--fs-10);
  font-weight: 500;
  color: var(--accent-strong);
}

.section__rows {
  list-style: none;
  margin: 0;
  padding: 0;
}

.inbox-row {
  border-bottom: 1px solid var(--border-1);
}

.inbox-row--open {
  background: var(--bg-3);
}

.inbox-row__title {
  display: block;
  width: 100%;
  border: 0;
  background: none;
  padding: 10px 16px 10px 36px;
  text-align: left;
  font-family: var(--font-sans);
  font-size: var(--fs-13);
  font-weight: 500;
  color: var(--text-strong);
  cursor: pointer;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.inbox-row__title:hover {
  background: var(--bg-2);
}

.inbox-row__title:focus-visible {
  outline: 2px solid var(--focus-ring);
  outline-offset: -2px;
}
</style>
