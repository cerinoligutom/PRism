<script setup lang="ts">
import { computed } from "vue";

import type { Row } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismLabel from "@/components/ui/PRismLabel.vue";
import PRismLines from "@/components/ui/PRismLines.vue";
import PRismStanding from "@/components/ui/PRismStanding.vue";
import PRismState from "@/components/ui/PRismState.vue";
import PRismTipText from "@/components/ui/PRismTipText.vue";
import PRismTitle from "@/components/ui/PRismTitle.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatExactTime, formatFiles } from "@/lib/format";
import { authorName } from "@/lib/names";
import { paneStandings, stateKind, stateTime, STATE_INFO } from "@/lib/signals";
import { stateTip } from "@/lib/tips";

const props = defineProps<{
  row: Row;
  now: number;
}>();

const author = computed<string>(() => authorName(props.row));
const kind = computed(() => stateKind(props.row));
const time = computed<string | null>(() => stateTime(props.row, props.now));
const timeLabel = computed<string>(() =>
  time.value === null ? "" : `${STATE_INFO[kind.value].word} ${time.value}`,
);
const standings = computed(() => paneStandings(props.row, props.now));
</script>

<template>
  <div class="identity">
    <h2 class="detail__title"><PRismTitle :title="row.title" /></h2>
    <div class="detail__meta">
      <PRismTooltip :text="stateTip(kind).text" :as-child="true">
        <PRismState :kind="kind" look="label" />
      </PRismTooltip>
      <PRismTooltip v-if="time !== null" :as-child="true">
        <span class="detail__time">{{ time }}</span>
        <template #content>
          <PRismTipText :text="timeLabel" :note="formatExactTime(row.status_since)" />
        </template>
      </PRismTooltip>
      <PRismStanding
        v-for="(state, index) in standings"
        :key="`${state.kind}-${index}`"
        :standing="state"
        :now="now"
        size="pane"
        :active="true"
      />
      <span class="detail__author">
        <PRismAvatar
          :login="author"
          :avatar-url="row.author?.avatar_url ?? null"
          size="sm"
          :tooltip="null"
        />
        {{ author }}
      </span>
      <span class="mono detail__branches">{{ row.head_branch }} <span aria-hidden="true">&rarr;</span> {{ row.base_branch }}</span>
      <span class="detail__size">
        <PRismLines :added="row.additions" :removed="row.deletions" blocks :active="true" />
        {{ formatFiles(row.changed_files) }}
      </span>
      <PRismLabel
        v-for="label in row.labels"
        :key="label.name"
        :name="label.name"
        :color="label.color"
      />
    </div>
  </div>
</template>

<style scoped>
.detail__title {
  font-size: var(--fs-20);
  line-height: 1.3;
  font-weight: 600;
  color: var(--text-strong);
  text-wrap: pretty;
  overflow-wrap: anywhere;
}

.detail__meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 10px;
  margin-top: 10px;
  font-size: var(--fs-12);
  color: var(--text-mute);
}

.detail__time {
  display: inline-flex;
  align-items: center;
  height: 24px;
  font-variant-numeric: tabular-nums;
}

.detail__author {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
}

.detail__branches {
  min-width: 0;
  overflow-wrap: anywhere;
}

.detail__size {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  font-variant-numeric: tabular-nums;
}

.mono {
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
}
</style>
