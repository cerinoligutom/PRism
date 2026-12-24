<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted } from "vue";
import { ArrowDown, ArrowUp } from "@lucide/vue";

import HistoryNotice from "@/components/stats/HistoryNotice.vue";
import WorkChart from "@/components/stats/WorkChart.vue";
import WorkList from "@/components/stats/WorkList.vue";
import WorkTable from "@/components/stats/WorkTable.vue";
import { WORK_STAT_ICONS } from "@/components/stats/workStatIcons";
import ListPage from "@/components/shell/ListPage.vue";
import PRismEmpty from "@/components/ui/PRismEmpty.vue";
import PRismSegmented from "@/components/ui/PRismSegmented.vue";
import PRismStat from "@/components/ui/PRismStat.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useNowSeconds } from "@/composables/useNowSeconds";
import {
  emptyWorkStats,
  historyCompared,
  historyProblem,
  historyProgress,
  isWorkEmpty,
  workTiles,
} from "@/lib/workStats";
import {
  isWorkRange,
  RANGE_OPTIONS,
  spanSummary,
} from "@/lib/workSpan";
import { useAccountsStore } from "@/stores/accounts";
import { useSyncStore } from "@/stores/sync";
import { useWorkStore } from "@/stores/work";

const accounts = useAccountsStore();
const sync = useSyncStore();
const work = useWorkStore();
const now = useNowSeconds();

const shownRange = computed(() => work.shown?.range ?? work.range);
const shownSpan = computed(() => work.shown?.span ?? work.span);
const stats = computed(() => work.shown?.stats ?? emptyWorkStats(shownSpan.value));
const covered = computed(() => work.covered);
const compared = computed(() => historyCompared(work.knownSince, shownSpan.value));
const summary = computed(() =>
  spanSummary(shownRange.value, shownSpan.value, now.value, compared.value),
);
const tiles = computed(() => workTiles(stats.value, compared.value));
const nothing = computed(() => isWorkEmpty(stats.value));
const failed = computed(
  () =>
    historyProblem(work.statuses, accounts.selectedId) !== null &&
    !historyProgress(work.statuses, accounts.selectedId).loading,
);

function onRange(value: string): void {
  if (isWorkRange(value)) work.setRange(value);
}

onMounted(() => {
  work.start();
});

onBeforeUnmount(() => {
  work.stop();
});
</script>

<template>
  <ListPage title="Stats" :summary="summary">
    <template #actions>
      <div class="stats__range">
        <PRismSegmented
          :model-value="work.range"
          :options="RANGE_OPTIONS"
          aria-label="Time"
          @update:model-value="onRange"
        />
      </div>
    </template>

    <div class="stats">
      <HistoryNotice
        :statuses="work.statuses"
        :account-id="accounts.selectedId"
        :span="work.span"
        :has-numbers="!nothing"
        :suppress-problem="sync.mainProblem !== null"
        @retry="work.retryHistory"
      />

      <div
        v-if="work.shown !== null"
        class="stats__body"
        :class="{ 'stats__body--waiting': !covered }"
        :aria-busy="covered ? undefined : 'true'"
      >
        <PRismEmpty
          v-if="nothing && covered"
          class="stats__empty"
          title="Nothing in this time"
          text="Pull requests you open or review are counted here."
        />
        <PRismEmpty
          v-else-if="nothing && failed"
          class="stats__empty"
          title="No stats yet"
          text="They appear once your past pull requests are loaded."
        />
        <div v-else-if="nothing" aria-hidden="true">
          <div class="stats__tiles">
            <span v-for="index in 6" :key="index" class="stats__placeholder"></span>
          </div>
          <div class="stats__pair stats__pair--charts">
            <span
              v-for="index in 2"
              :key="index"
              class="stats__placeholder stats__placeholder--chart"
            ></span>
          </div>
        </div>
        <template v-else>
          <div class="stats__tiles">
            <PRismTooltip
              v-for="tile in tiles"
              :key="tile.id"
              :text="tile.tooltip"
              :as-child="true"
            >
              <PRismStat
                :icon="WORK_STAT_ICONS[tile.id]"
                :tone="tile.tone"
                :label="tile.label"
                :value="tile.value"
                :rest="tile.rest"
                size="lg"
                tabindex="0"
              >
                <span v-if="tile.change === null" class="stats-delta" aria-hidden="true"></span>
                <template v-else-if="tile.change.direction === 'same'">same as before</template>
                <template v-else>
                  <span
                    class="stats-delta"
                    :class="`stats-delta--${tile.change.tone}`"
                    aria-hidden="true"
                  >
                    <ArrowUp
                      v-if="tile.change.direction === 'up'"
                      class="stats-delta__arrow"
                      aria-hidden="true"
                    />
                    <ArrowDown v-else class="stats-delta__arrow" aria-hidden="true" />
                    {{ tile.change.amount }}
                  </span>
                  <span aria-hidden="true">from {{ tile.change.from }}</span>
                  <span class="sr-only">{{ tile.change.label }}</span>
                </template>
              </PRismStat>
            </PRismTooltip>
          </div>

          <div class="stats__pair stats__pair--charts">
            <WorkChart
              kind="merged"
              :stats="stats"
              :range="shownRange"
              :span="shownSpan"
              :now="now"
            />
            <WorkChart
              kind="reviewed"
              :stats="stats"
              :range="shownRange"
              :span="shownSpan"
              :now="now"
            />
          </div>

          <div class="stats__pair stats__pair--tables">
            <WorkTable kind="repositories" :stats="stats" />
            <WorkTable kind="people" :stats="stats" />
          </div>

          <WorkList :stats="stats" :range="shownRange" />
        </template>
      </div>
    </div>
  </ListPage>
</template>

<style scoped>
.stats__range {
  display: flex;
}

.stats {
  container: stats / inline-size;
  min-width: 0;
  padding: 16px 20px 0;
}

.stats__body {
  min-width: 0;
}

.stats__body--waiting {
  opacity: 0.6;
}

.stats__tiles {
  display: grid;
  grid-template-columns: repeat(6, minmax(0, 1fr));
  gap: 10px;
}

.stats__tiles :deep(.stat__note) {
  white-space: nowrap;
}

.stats__pair {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
  margin-top: 10px;
}

.stats-delta {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  font-weight: 600;
}

.stats-delta--better {
  color: var(--success);
}

.stats-delta--worse {
  color: var(--warning);
}

.stats-delta--even {
  color: var(--text-mute);
}

.stats-delta__arrow {
  flex: none;
  width: 12px;
  height: 12px;
  stroke-width: 2.75;
}

.stats__empty {
  min-height: 300px;
}

.stats__placeholder {
  height: 94px;
  border-radius: var(--r-3);
  background: var(--bg-3);
}

.stats__placeholder--chart {
  height: 281px;
}

@container stats (width < 1020px) {
  .stats__tiles {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
}

@container stats (width < 860px) {
  .stats__pair--tables {
    grid-template-columns: minmax(0, 1fr);
  }
}

@container stats (width < 700px) {
  .stats__pair--charts {
    grid-template-columns: minmax(0, 1fr);
  }
}

@container stats (width < 480px) {
  .stats__tiles {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@container list (width < 460px) {
  .stats__range :deep(.segmented button) {
    padding: 0 7px;
  }
}
</style>
