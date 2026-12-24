<script setup lang="ts">
import { computed, ref } from "vue";
import { ChevronDown, ChevronRight, Info } from "@lucide/vue";

import type { PullRequestKey, Row, Section } from "@/api/types";
import InboxRow from "@/components/inbox/InboxRow.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { keyText } from "@/lib/keys";
import { splitOlderRows, type SectionGroup } from "@/lib/sections";

const props = defineProps<{
  group: SectionGroup;
  showColumns: boolean;
  folded: boolean;
  recentDays: number;
  now: number;
  compact: boolean;
  openKey: string | null;
}>();

const emit = defineEmits<{
  toggle: [section: Section];
  open: [key: PullRequestKey];
  "open-ask": [key: PullRequestKey, askKey: string];
  "open-github": [url: string];
  archive: [key: PullRequestKey];
}>();

const showOlder = ref(false);

const split = computed(() => splitOlderRows(props.group.rows, props.recentDays, props.now));
const displayedRows = computed<readonly Row[]>(() =>
  showOlder.value ? props.group.rows : split.value.recent,
);
const fresh = computed(() => props.group.rows.filter((row) => row.is_new).length);
const headingId = computed(() => `section-${props.group.section}`);
const bodyId = computed(() => `section-body-${props.group.section}`);
const olderLabel = computed(
  () => `${split.value.older.length} more without an update in ${props.recentDays} ${props.recentDays === 1 ? "day" : "days"}.`,
);
</script>

<template>
  <section class="section" :aria-labelledby="headingId">
    <header class="section__head">
      <h2 :id="headingId" class="section__title">
        <button
          type="button"
          class="section__toggle"
          :aria-expanded="!props.folded"
          :aria-controls="bodyId"
          @click="emit('toggle', props.group.section)"
        >
          <ChevronRight v-if="props.folded" class="icon icon--sm" aria-hidden="true" />
          <ChevronDown v-else class="icon icon--sm" aria-hidden="true" />
          {{ props.group.name }}
        </button>
        <PRismTooltip :text="props.group.explanation" :as-child="true">
          <button
            type="button"
            class="section__info"
            :aria-label="`About ${props.group.name}`"
          >
            <Info class="icon icon--sm" aria-hidden="true" />
          </button>
        </PRismTooltip>
        <span class="section__count">{{ props.group.rows.length }}</span>
        <span v-if="fresh > 0" class="section__new">{{ fresh }} new</span>
      </h2>
      <span v-if="props.showColumns" class="section__columns" aria-hidden="true">
        <span>Threads</span>
        <span>Reviewers</span>
        <span>Checks</span>
        <span>Status</span>
      </span>
    </header>

    <div v-if="!props.folded" :id="bodyId">
      <ul class="section__rows">
        <li v-for="row in displayedRows" :key="keyText(row.key)">
          <InboxRow
            :row="row"
            :now="props.now"
            :compact="props.compact"
            :open="props.openKey === keyText(row.key)"
            @open="(key) => emit('open', key)"
            @open-ask="(key, askKey) => emit('open-ask', key, askKey)"
            @open-github="(url) => emit('open-github', url)"
            @archive="(key) => emit('archive', key)"
          />
        </li>
      </ul>
      <div v-if="split.older.length > 0 && !showOlder" class="section__older">
        {{ olderLabel }}
        <button type="button" @click="showOlder = true">Show</button>
      </div>
    </div>
  </section>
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

.section__head {
  position: sticky;
  top: 0;
  z-index: 2;
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  height: 34px;
  padding: 0 16px 0 12px;
  background: color-mix(in oklab, var(--bg-2) 94%, transparent);
  backdrop-filter: blur(8px);
  border-bottom: 1px solid var(--border-1);
}

.section + .section .section__head {
  border-top: 1px solid var(--border-1);
  margin-top: -1px;
}

.section__title {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
  margin: 0;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
}

.section__toggle {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
  padding: 0;
  border: 0;
  background: none;
  font: inherit;
  color: inherit;
  cursor: pointer;
}

.section__toggle .icon {
  color: var(--text-faint);
}

.section__count {
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  font-weight: 500;
  line-height: 1;
  color: var(--text-faint);
}

.section__new {
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-weight: 500;
  line-height: 1;
  color: var(--accent-strong);
}

.section__info {
  display: inline-flex;
  align-items: center;
  padding: 0;
  border: 0;
  background: none;
  color: var(--text-faint);
  cursor: pointer;
}

.section__info:hover {
  color: var(--text);
}

.section__columns {
  display: grid;
  grid-template-columns: var(--stat-columns);
  column-gap: 14px;
  font-size: var(--fs-10);
  color: var(--text-faint);
}

.section__rows {
  list-style: none;
  margin: 0;
  padding: 0;
}

.section__older {
  padding: 9px 16px 9px 58px;
  font-size: var(--fs-11);
  color: var(--text-faint);
  border-bottom: 1px solid var(--border-1);
}

.section__older button {
  background: none;
  border: 0;
  padding: 0;
  color: var(--text-mute);
  font: inherit;
  text-decoration: underline;
  text-underline-offset: 2px;
  cursor: pointer;
}

@container list (width < 780px) {
  .section__columns {
    display: none;
  }
}

:root[data-density="compact"] .section__head {
  height: 30px;
}
</style>
