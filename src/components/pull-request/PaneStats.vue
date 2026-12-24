<script setup lang="ts">
import { computed } from "vue";

import type { Stats } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { activitySummary, factTiles } from "@/lib/pullRequestStats";

const props = defineProps<{
  stats: Stats;
  now: number;
}>();

const tiles = computed(() => factTiles(props.stats, props.now));
const hasValues = computed(() => tiles.value.some((tile) => tile.value !== null));
const activity = computed(() => activitySummary(props.stats, props.now));
const activityLine = computed(() => {
  const { line, botText } = activity.value;
  const botStart = botText === "" ? -1 : line.indexOf(botText);
  if (botStart < 0) return { before: line, bots: "", after: "" };
  return {
    before: line.slice(0, botStart),
    bots: botText,
    after: line.slice(botStart + botText.length),
  };
});
</script>

<template>
  <div v-if="hasValues" class="facts">
    <div v-for="tile in tiles" :key="tile.id" class="fact">
      <div v-if="tile.value !== null" class="fact__value">
        {{ tile.value }} <small v-if="tile.note !== null">{{ tile.note }}</small>
      </div>
      <div v-else class="fact__value none">-</div>
      <div class="fact__label">{{ tile.label }}</div>
    </div>
  </div>
  <div v-if="activity.line !== ''" class="activity">
    <span class="activity__people">
      <PRismAvatar
        v-for="person in activity.participants"
        :key="person.login"
        :login="person.login"
        :avatar-url="person.avatar_url"
        size="sm"
        :tooltip="person.login"
      />
    </span>
    <PRismTooltip
      :text="activity.tooltip"
      :disabled="activity.tooltip === ''"
      :as-child="true"
    >
      <span class="activity__line" tabindex="0">{{ activityLine.before }}<span
          v-if="activityLine.bots !== ''"
          class="activity__bots"
        >{{ activityLine.bots }}</span>{{ activityLine.after }}</span>
    </PRismTooltip>
  </div>
</template>

<style scoped>
.facts {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 8px;
  margin-top: 16px;
}

.fact {
  padding: 9px 11px 10px;
  border-radius: var(--r-3);
  background: var(--bg-2);
  border: 1px solid var(--border-1);
  min-width: 0;
}

.fact__value {
  font: 500 var(--fs-16)/1.25 var(--font-sans);
  color: var(--text-strong);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.fact__value small {
  font-size: var(--fs-11);
  color: var(--text-faint);
  font-weight: 400;
}

.fact__value.none {
  color: var(--text-disabled);
}

.fact__label {
  margin-top: 1px;
  font-size: var(--fs-10);
  color: var(--text-faint);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.activity {
  display: flex;
  align-items: center;
  gap: 9px;
  flex-wrap: wrap;
  margin-top: 10px;
  font-size: var(--fs-11);
  color: var(--text-faint);
  min-width: 0;
}

.activity__people {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  flex: none;
}

.activity__line {
  min-width: 0;
  overflow-wrap: anywhere;
  color: var(--text-mute);
}

.activity__bots {
  color: var(--text-faint);
}

@container detail (width < 520px) {
  .facts {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
