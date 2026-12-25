<script setup lang="ts">
import { computed, ref } from "vue";
import { ExternalLink } from "@lucide/vue";

import type { CheckCounts, CheckRun } from "@/api/types";
import PRismCheckSign from "@/components/ui/PRismCheckSign.vue";
import PRismMeter from "@/components/ui/PRismMeter.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useOpenLink } from "@/composables/useOpenLink";
import { formatNumber } from "@/lib/format";
import { segmentsText } from "@/lib/asks";
import { groupChecks, type CheckView } from "@/lib/pullRequestAsks";
import { checkParts, checksLabel, checksWords } from "@/lib/signals";
import CheckOutcomeSign from "./CheckOutcomeSign.vue";
import LineChevron from "./LineChevron.vue";
import PaneBlock from "./PaneBlock.vue";

const props = defineProps<{
  checks: readonly CheckRun[];
  counts: CheckCounts;
  now: number;
}>();

const passedOpen = ref(false);
const { openLink } = useOpenLink();
const groups = computed(() => groupChecks(props.checks, props.now));
const words = computed(() => segmentsText(checksWords(props.counts)));
const parts = computed(() => checkParts(props.counts));
/** "10 passed, 2 skipped". A skipped check stops nothing, but it hasn't checked anything either. */
const passedText = computed(() => {
  const { passed } = groups.value;
  const skipped = passed.filter((view) => view.check.outcome === "skipped").length;
  const texts: string[] = [];
  if (passed.length > skipped) texts.push(`${formatNumber(passed.length - skipped)} passed`);
  if (skipped > 0) texts.push(`${formatNumber(skipped)} skipped`);
  return texts.join(", ");
});

function rowKey(view: CheckView, index: number): string {
  return `${view.label}-${view.check.outcome}-${index}`;
}

function openCheck(check: CheckRun): void {
  if (check.url === null) return;
  void openLink(check.url);
}
</script>

<template>
  <PaneBlock
    id="checks"
    data-jump-section="checks"
    heading-id="checks-title"
    label="Checks"
  >
    <template #mark>
      <PRismTooltip :text="checksLabel(props.counts)" :as-child="true">
        <span class="checks-meter">
          <PRismMeter :parts="parts" size="pane" />
        </span>
      </PRismTooltip>
    </template>
    <template #right>{{ words }}</template>

    <button
      v-for="(view, index) in groups.failed"
      :key="rowKey(view, index)"
      type="button"
      class="check"
      :disabled="view.check.url === null"
      @click="openCheck(view.check)"
    >
      <span class="check__sign"><CheckOutcomeSign :outcome="view.check.outcome" /></span>
      <span class="check__text">
        <span class="check__label">{{ view.label }}</span>
        <ExternalLink
          v-if="view.check.url !== null"
          class="icon icon--xs check__open"
          aria-hidden="true"
        />
      </span>
      <time v-if="view.duration !== null">{{ view.duration }}</time>
    </button>

    <button
      v-for="(view, index) in groups.running"
      :key="rowKey(view, index + 1000)"
      type="button"
      class="check"
      :disabled="view.check.url === null"
      @click="openCheck(view.check)"
    >
      <span class="check__sign"><CheckOutcomeSign :outcome="view.check.outcome" /></span>
      <span class="check__text">
        <span class="check__label">{{ view.label }}</span>
        <ExternalLink
          v-if="view.check.url !== null"
          class="icon icon--xs check__open"
          aria-hidden="true"
        />
      </span>
      <time v-if="view.duration !== null">{{ view.duration }}</time>
    </button>

    <template v-if="groups.passed.length > 0">
      <button
        type="button"
        class="check check--toggle"
        :aria-expanded="passedOpen"
        @click="passedOpen = !passedOpen"
      >
        <span class="check__sign"><PRismCheckSign state="passed" :size="14" /></span>
        <span class="check__text">
          <span class="check__label">{{ passedText }}</span>
          <LineChevron :open="passedOpen" />
        </span>
      </button>
      <template v-if="passedOpen">
        <button
          v-for="(view, index) in groups.passed"
          :key="rowKey(view, index + 2000)"
          type="button"
          class="check"
          :disabled="view.check.url === null"
          @click="openCheck(view.check)"
        >
          <span class="check__sign"><CheckOutcomeSign :outcome="view.check.outcome" /></span>
          <span class="check__text">
            <span class="check__label">{{ view.label }}</span>
            <ExternalLink
              v-if="view.check.url !== null"
              class="icon icon--xs check__open"
              aria-hidden="true"
            />
          </span>
          <time v-if="view.check.outcome === 'skipped'">Skipped</time>
          <time v-else-if="view.duration !== null">{{ view.duration }}</time>
        </button>
      </template>
    </template>
  </PaneBlock>
</template>

<style scoped>
.checks-meter {
  display: block;
  flex: 0 1 120px;
  min-width: 0;
}

.check {
  display: grid;
  grid-template-columns: 20px minmax(0, 1fr) auto;
  align-items: center;
  gap: 10px;
  width: 100%;
  height: 28px;
  min-width: 0;
  padding: 0;
  border: 0;
  background: none;
  font: inherit;
  font-size: var(--fs-12);
  font-variant-numeric: tabular-nums;
  color: var(--text);
  text-align: left;
  cursor: pointer;
}

.check__sign {
  display: grid;
  justify-self: center;
}

.check:disabled {
  cursor: default;
}

.check:hover:not(:disabled) .check__label {
  color: var(--text-strong);
}

.check__text {
  display: flex;
  align-items: center;
  gap: 4px;
  min-width: 0;
}

.check__label {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.check__open {
  visibility: hidden;
  color: var(--text-faint);
}

.check:hover:not(:disabled) .check__open,
.check:focus-visible .check__open {
  visibility: visible;
}

.check time {
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
}
</style>
