<script setup lang="ts">
import { BookOpen, CircleQuestionMark } from "@lucide/vue";
import { RouterLink } from "vue-router";

import AskMark from "@/components/ui/AskMark.vue";
import PRismCheckSign from "@/components/ui/PRismCheckSign.vue";
import PRismFace from "@/components/ui/PRismFace.vue";
import PRismIconButton from "@/components/ui/PRismIconButton.vue";
import PRismMeter from "@/components/ui/PRismMeter.vue";
import PRismPopover from "@/components/ui/PRismPopover.vue";
import PRismState from "@/components/ui/PRismState.vue";
import type { AskKind, ReviewerProgress } from "@/api/types";
import {
  GUIDE_ASK_BOXES,
  GUIDE_LEGEND,
  GUIDE_CHECKS,
  GUIDE_CHECK_ORDER,
  GUIDE_REVIEWERS,
  GUIDE_REVIEWER_ORDER,
  GUIDE_STATES,
  GUIDE_STATE_ORDER,
  GUIDE_THREADS,
  GUIDE_THREAD_ORDER,
  guideAskEntry,
  guideReviewerEntry,
} from "@/lib/guide";
import {
  sampleChecks,
  sampleReviewerFace,
  sampleYouFace,
} from "@/lib/guideSample";
import type { Part } from "@/lib/signals";

type ShownCheck = "passed" | "running" | "failed";

const askKinds: readonly AskKind[] = GUIDE_ASK_BOXES.flatMap((box) => box.kinds);
const reviewerKinds: readonly ReviewerProgress[] = GUIDE_REVIEWER_ORDER.filter(
  (kind) => !("like" in GUIDE_REVIEWERS[kind]),
);
const checkKinds = GUIDE_CHECK_ORDER.filter(
  (kind): kind is ShownCheck => kind !== "none",
);

function checkDone(kind: ShownCheck): number {
  const checks = sampleChecks(kind);
  return checks.passed + checks.failed;
}

function checkTotal(kind: ShownCheck): number {
  return sampleChecks(kind).total;
}

function threadPart(kind: (typeof GUIDE_THREAD_ORDER)[number]): readonly Part[] {
  return [{ kind, count: 1 }];
}
</script>

<template>
  <PRismPopover size="lg" side="bottom" align="end" :as-child="true">
    <PRismIconButton :label="GUIDE_LEGEND.button">
      <CircleQuestionMark class="icon" aria-hidden="true" />
    </PRismIconButton>
    <template #content>
      <div class="legend">
        <section class="legend__group">
          <h3>{{ GUIDE_LEGEND.headings.state }}</h3>
          <div class="legend__grid">
            <div v-for="kind in GUIDE_STATE_ORDER" :key="kind" class="legend__item">
              <span class="legend__sign"><PRismState :kind="kind" /></span>
              {{ GUIDE_STATES[kind].short }}
            </div>
          </div>
        </section>

        <section class="legend__group">
          <h3>{{ GUIDE_LEGEND.headings.asks }}</h3>
          <div class="legend__grid">
            <div v-for="kind in askKinds" :key="kind" class="legend__item">
              <span class="legend__sign"><AskMark :kind="kind" look="new" /></span>
              {{ guideAskEntry(kind).short }}
            </div>
          </div>
        </section>

        <section class="legend__group">
          <h3>{{ GUIDE_LEGEND.headings.threads }}</h3>
          <div class="legend__grid">
            <div v-for="kind in GUIDE_THREAD_ORDER" :key="kind" class="legend__item">
              <span class="legend__sign">
                <PRismMeter :parts="threadPart(kind)" :style="{ width: '16px' }" />
              </span>
              {{ GUIDE_THREADS[kind].short }}
            </div>
          </div>
        </section>

        <section class="legend__group">
          <h3>{{ GUIDE_LEGEND.headings.reviewers }}</h3>
          <div class="legend__grid">
            <div v-for="kind in reviewerKinds" :key="kind" class="legend__item">
              <span class="legend__sign"><PRismFace :state="sampleReviewerFace(kind)" /></span>
              {{ guideReviewerEntry(kind).short }}
            </div>
            <div class="legend__item">
              <span class="legend__sign"><PRismFace :state="sampleYouFace()" /></span>
              {{ GUIDE_LEGEND.you }}
            </div>
          </div>
        </section>

        <section class="legend__group">
          <h3>{{ GUIDE_LEGEND.headings.checks }}</h3>
          <div class="legend__grid">
            <div v-for="kind in checkKinds" :key="kind" class="legend__item">
              <span class="legend__sign">
                <PRismCheckSign
                  :state="kind"
                  :done="checkDone(kind)"
                  :total="checkTotal(kind)"
                />
              </span>
              {{ GUIDE_CHECKS[kind].short }}
            </div>
          </div>
        </section>

        <div class="legend__foot">
          <span>{{ GUIDE_LEGEND.foot }}</span>
          <RouterLink to="/guide" class="legend__link">
            <BookOpen class="icon legend__book" aria-hidden="true" />
            {{ GUIDE_LEGEND.link }}
          </RouterLink>
        </div>
      </div>
    </template>
  </PRismPopover>
</template>

<style scoped>
.legend {
  display: flex;
  flex-direction: column;
  padding: 4px 2px 0;
  font-size: var(--fs-11);
  line-height: 18px;
  color: var(--text-mute);
}

.legend__group h3 {
  margin: 9px 0 3px;
  font-size: var(--fs-10);
  font-weight: 600;
  color: var(--text-faint);
}

.legend__grid {
  display: grid;
  grid-template-columns: repeat(3, max-content);
  column-gap: 20px;
}

.legend__item {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 25px;
  white-space: nowrap;
}

.legend__sign {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex: none;
  width: 20px;
}

.legend__foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  margin: 8px -10px 0;
  padding: 8px 10px 0;
  border-top: 1px solid var(--border-2);
  color: var(--text-faint);
  white-space: nowrap;
}

.legend__link {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-weight: 600;
  color: var(--accent-strong);
  text-decoration: none;
}

.legend__link:hover {
  text-decoration: underline;
}

.legend__book {
  width: 13px;
  height: 13px;
}
</style>
