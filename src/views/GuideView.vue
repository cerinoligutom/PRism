<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from "vue";
import { RouterLink } from "vue-router";
import { Eye } from "@lucide/vue";

import GuideBox from "@/components/guide/GuideBox.vue";
import GuideLine from "@/components/guide/GuideLine.vue";
import GuideRow from "@/components/guide/GuideRow.vue";
import PageHead from "@/components/shell/PageHead.vue";
import WaitingSign from "@/components/signals/WaitingSign.vue";
import { WORK_STAT_ICONS } from "@/components/stats/workStatIcons";
import AskMark from "@/components/ui/AskMark.vue";
import PRismCheckSign from "@/components/ui/PRismCheckSign.vue";
import PRismCount from "@/components/ui/PRismCount.vue";
import PRismFace from "@/components/ui/PRismFace.vue";
import PRismJumpBar from "@/components/ui/PRismJumpBar.vue";
import PRismLogo from "@/components/ui/PRismLogo.vue";
import PRismMeter from "@/components/ui/PRismMeter.vue";
import PRismStanding from "@/components/ui/PRismStanding.vue";
import PRismState from "@/components/ui/PRismState.vue";
import SectionIcon from "@/components/ui/SectionIcon.vue";
import { useJumpScroll } from "@/composables/useJumpScroll";
import { useNowSeconds } from "@/composables/useNowSeconds";
import {
  GUIDE_ASK_BOXES,
  GUIDE_CHECKS,
  GUIDE_CHECKS_FOOT,
  GUIDE_CHECK_ORDER,
  GUIDE_CHECK_SKIPPED,
  GUIDE_NEW_SEEN_FOOT,
  GUIDE_OPENED_BOXES,
  GUIDE_PANE_STATS,
  GUIDE_REVIEWERS,
  GUIDE_REVIEWER_EXTRAS,
  GUIDE_REVIEWER_ORDER,
  GUIDE_PAGE,
  GUIDE_SECTIONS,
  GUIDE_SECTION_BOXES,
  GUIDE_SIGNAL_BOXES,
  GUIDE_STANDINGS,
  GUIDE_STANDING_ORDER,
  GUIDE_STATES,
  GUIDE_STATE_BOXES,
  GUIDE_STATE_ORDER,
  GUIDE_THREADS,
  GUIDE_THREADS_FOOT,
  GUIDE_THREADS_TOTAL,
  GUIDE_THREAD_ORDER,
  GUIDE_TONES,
  GUIDE_TONE_ORDER,
  GUIDE_WAITING_BOX,
  GUIDE_WORK_BOXES,
  GUIDE_WORK_STATS,
  guideAskEntry,
  guideNewSeen,
  guideReviewerEntry,
  type GuideSection,
} from "@/lib/guide";
import {
  sampleChecks,
  sampleRow,
  sampleStandingRow,
  sampleStats,
  sampleThreads,
  sampleReviewer,
  sampleReviewerFace,
  sampleTeamFace,
  sampleYouFace,
} from "@/lib/guideSample";
import { pullRequestStats } from "@/lib/pullRequestStats";
import { detectOs } from "@/lib/platform";
import { rem } from "@/lib/rem";
import { NEEDS_YOU_SECTIONS, SECTION_INFO, SECTION_ORDER } from "@/lib/sections";
import {
  approvalsCount,
  checksCount,
  standing,
  STATE_INFO,
  threadsCount,
  type Count,
  type Standing,
} from "@/lib/signals";
import { WORK_STATS } from "@/lib/workStats";
import { statIcon } from "@/components/pull-request/paneStatIcons";

interface CheckSample {
  readonly state: (typeof GUIDE_CHECK_ORDER)[number];
  readonly done: number;
  readonly total: number;
  readonly count: Count | null;
}

const now = useNowSeconds();
const scrollEl = ref<HTMLElement | null>(null);
const newSeenLines = guideNewSeen(detectOs());

const jumpLinks = computed(() =>
  GUIDE_SECTIONS.map((section: GuideSection) => ({
    id: section.id,
    label: section.jump,
    ariaLabel: null,
  })),
);

const {
  activeSection,
  updateActiveSection,
  onScroll,
  scrollToSection,
  cancelProgrammaticScroll,
} = useJumpScroll({
  getContainer: () => scrollEl.value,
  links: jumpLinks,
});

const leftAskBoxes = GUIDE_ASK_BOXES.slice(0, 2);
const rightAskBoxes = GUIDE_ASK_BOXES.slice(2);
const needsYouSections = SECTION_ORDER.filter((section) => NEEDS_YOU_SECTIONS.has(section));
const otherSections = SECTION_ORDER.filter((section) => !NEEDS_YOU_SECTIONS.has(section));
const reviewerKinds = GUIDE_REVIEWER_ORDER.filter(
  (kind) => !("like" in GUIDE_REVIEWERS[kind]),
);

const sampleThreadCount = threadsCount(sampleThreads());
const sampleApprovals = approvalsCount([
  sampleReviewer("ada", "approved"),
  sampleReviewer("chi", "pending"),
  sampleReviewer("farah-h", "pending"),
]);

const checkSamples: readonly CheckSample[] = GUIDE_CHECK_ORDER.map((state) => {
  const checks = sampleChecks(state);
  return {
    state,
    done: checks.passed + checks.failed,
    total: checks.total,
    count: checksCount(checks),
  };
});

const statsRow = computed(() => sampleRow(now.value));
const statsGroups = computed(() =>
  pullRequestStats(statsRow.value, sampleStats(now.value), now.value),
);

function standingFor(kind: (typeof GUIDE_STANDING_ORDER)[number]): Standing {
  return standing(sampleStandingRow(kind, now.value), now.value);
}

function threadParts(kind: (typeof GUIDE_THREAD_ORDER)[number]) {
  return [{ kind, count: 1 }];
}

onMounted(() => {
  void nextTick().then(() => updateActiveSection());
  const ready = document.fonts?.ready;
  if (ready !== undefined) {
    void ready.then(() => updateActiveSection());
  }
});
</script>

<template>
  <main class="guide">
    <PageHead :title="GUIDE_PAGE.title" :summary="GUIDE_PAGE.summary" />
    <div
      ref="scrollEl"
      class="guide__scroll scroll"
      @scroll.passive="onScroll"
      @wheel.passive="cancelProgrammaticScroll"
      @touchmove.passive="cancelProgrammaticScroll"
    >
      <PRismJumpBar
        class="guide__jump"
        :links="jumpLinks"
        :active="activeSection"
        :label="GUIDE_PAGE.title"
        @jump="scrollToSection"
      />
      <div class="guide__body">
        <section
          v-for="section in GUIDE_SECTIONS"
          :id="section.id"
          :key="section.id"
          class="guide__section"
          :data-jump-section="section.id"
        >
          <h2 class="guide__heading">{{ section.heading }}</h2>
          <p class="guide__intro">{{ section.intro }}</p>

          <template v-if="section.id === 'row'">
            <GuideRow />
          </template>

          <template v-else-if="section.id === 'state'">
            <div class="guide__cards">
              <GuideBox :head="GUIDE_STATE_BOXES.icon.head">
                <GuideLine
                  v-for="kind in GUIDE_STATE_ORDER"
                  :key="kind"
                  :text="GUIDE_STATES[kind].text"
                >
                  <PRismState :kind="kind" aria-hidden="true" />
                  <b>{{ STATE_INFO[kind].word }}</b>
                </GuideLine>
              </GuideBox>
              <GuideBox
                :head="GUIDE_STATE_BOXES.label.head"
                :foot="GUIDE_STATE_BOXES.label.foot"
              >
                <GuideLine
                  v-for="kind in GUIDE_STANDING_ORDER"
                  :key="kind"
                  :text="GUIDE_STANDINGS[kind]"
                >
                  <PRismStanding :standing="standingFor(kind)" :now="now" />
                </GuideLine>
              </GuideBox>
            </div>
          </template>

          <template v-else-if="section.id === 'asks'">
            <div class="guide__cards">
              <div class="guide__column">
                <GuideBox
                  v-for="box in leftAskBoxes"
                  :key="box.id"
                  :head="box.head"
                  :foot="box.foot"
                >
                  <GuideLine
                    v-for="kind in box.kinds"
                    :key="kind"
                    :short="guideAskEntry(kind).short"
                    :text="guideAskEntry(kind).text"
                  >
                    <AskMark :kind="kind" look="new" />
                    <AskMark :kind="kind" look="seen" />
                  </GuideLine>
                </GuideBox>
              </div>
              <div class="guide__column">
                <GuideBox
                  v-for="box in rightAskBoxes"
                  :key="box.id"
                  :head="box.head"
                  :foot="box.foot"
                >
                  <GuideLine
                    v-for="kind in box.kinds"
                    :key="kind"
                    :short="guideAskEntry(kind).short"
                    :text="guideAskEntry(kind).text"
                  >
                    <AskMark :kind="kind" look="new" />
                    <AskMark :kind="kind" look="seen" />
                  </GuideLine>
                </GuideBox>
                <GuideBox :head="GUIDE_WAITING_BOX.head">
                  <GuideLine :short="GUIDE_WAITING_BOX.short" :text="GUIDE_WAITING_BOX.text">
                    <WaitingSign />
                  </GuideLine>
                </GuideBox>
              </div>
            </div>
          </template>

          <template v-else-if="section.id === 'new-seen'">
            <GuideBox>
              <GuideLine
                v-for="line in newSeenLines"
                :key="line.id"
                :short="line.short"
                :text="line.text"
              >
                <span v-if="line.id === 'new'" class="new-dot" />
                <span v-else-if="line.id === 'number'" class="new-count">4</span>
                <span v-else-if="line.id === 'icon'" class="new-icon">
                  <PRismLogo class="new-icon__logo" />
                  <span class="new-count">4</span>
                </span>
                <Eye v-else class="guide__eye" aria-hidden="true" />
              </GuideLine>
              <template #foot>
                {{ GUIDE_NEW_SEEN_FOOT.text }}
                <RouterLink :to="GUIDE_NEW_SEEN_FOOT.to">{{ GUIDE_NEW_SEEN_FOOT.link }}</RouterLink>
              </template>
            </GuideBox>
          </template>

          <template v-else-if="section.id === 'signals'">
            <div class="guide__signals">
              <GuideBox
                class="guide__threads"
                :head="GUIDE_SIGNAL_BOXES.threads.head"
                :foot="GUIDE_THREADS_FOOT"
              >
                <GuideLine
                  v-for="kind in GUIDE_THREAD_ORDER"
                  :key="kind"
                  :short="GUIDE_THREADS[kind].short"
                  :text="GUIDE_THREADS[kind].text"
                >
                  <PRismMeter :parts="threadParts(kind)" :style="{ width: rem(34) }" />
                </GuideLine>
                <GuideLine :short="GUIDE_THREADS_TOTAL.short" :text="GUIDE_THREADS_TOTAL.text">
                  <PRismCount v-if="sampleThreadCount !== null" :count="sampleThreadCount" />
                </GuideLine>
              </GuideBox>

              <GuideBox class="guide__reviewers" :head="GUIDE_SIGNAL_BOXES.reviewers.head">
                <GuideLine
                  v-for="kind in reviewerKinds"
                  :key="kind"
                  :short="guideReviewerEntry(kind).short"
                  :text="guideReviewerEntry(kind).text"
                >
                  <PRismFace :state="sampleReviewerFace(kind)" />
                </GuideLine>
                <GuideLine
                  :short="GUIDE_REVIEWER_EXTRAS.ring.short"
                  :text="GUIDE_REVIEWER_EXTRAS.ring.text"
                >
                  <PRismFace :state="sampleYouFace()" />
                </GuideLine>
                <GuideLine
                  :short="GUIDE_REVIEWER_EXTRAS.team.short"
                  :text="GUIDE_REVIEWER_EXTRAS.team.text"
                >
                  <PRismFace :state="sampleTeamFace()" />
                </GuideLine>
                <GuideLine
                  :short="GUIDE_REVIEWER_EXTRAS.count.short"
                  :text="GUIDE_REVIEWER_EXTRAS.count.text"
                >
                  <PRismCount v-if="sampleApprovals !== null" :count="sampleApprovals" />
                </GuideLine>
              </GuideBox>

              <GuideBox class="guide__checks" :head="GUIDE_SIGNAL_BOXES.checks.head" :foot="GUIDE_CHECKS_FOOT">
                <GuideLine
                  v-for="sample in checkSamples"
                  :key="sample.state"
                  :short="GUIDE_CHECKS[sample.state].short"
                  :text="GUIDE_CHECKS[sample.state].text"
                >
                  <PRismCheckSign
                    :state="sample.state"
                    :done="sample.done"
                    :total="sample.total"
                  />
                  <PRismCount v-if="sample.count !== null" :count="sample.count" />
                </GuideLine>
                <GuideLine :short="GUIDE_CHECK_SKIPPED.short" :text="GUIDE_CHECK_SKIPPED.text">
                  <PRismCheckSign state="skipped" />
                </GuideLine>
              </GuideBox>
            </div>
          </template>

          <template v-else-if="section.id === 'sections'">
            <div class="guide__cards">
              <GuideBox :head="GUIDE_SECTION_BOXES.needsYou.head">
                <GuideLine
                  v-for="section in needsYouSections"
                  :key="section"
                  :text="SECTION_INFO[section].explanation"
                >
                  <SectionIcon :section="section" />
                  <b>{{ SECTION_INFO[section].name }}</b>
                </GuideLine>
              </GuideBox>
              <GuideBox
                :head="GUIDE_SECTION_BOXES.others.head"
                :foot="GUIDE_SECTION_BOXES.others.foot"
              >
                <GuideLine
                  v-for="section in otherSections"
                  :key="section"
                  :text="SECTION_INFO[section].explanation"
                >
                  <SectionIcon :section="section" />
                  <b>{{ SECTION_INFO[section].name }}</b>
                </GuideLine>
              </GuideBox>
            </div>
          </template>

          <template v-else-if="section.id === 'colours'">
            <GuideBox body="plain">
              <ul class="guide__colours">
                <li v-for="tone in GUIDE_TONE_ORDER" :key="tone" class="guide__colour">
                  <i class="guide__swatch" :class="`tone--${tone}`" aria-hidden="true" />
                  <span>
                    <b>{{ GUIDE_TONES[tone].name }}</b> {{ GUIDE_TONES[tone].text }}
                  </span>
                </li>
              </ul>
            </GuideBox>
          </template>

          <template v-else-if="section.id === 'opened'">
            <div class="guide__cards">
              <GuideBox
                :head="GUIDE_OPENED_BOXES.times.head"
                :foot="GUIDE_OPENED_BOXES.times.foot"
              >
                <GuideLine
                  v-for="stat in statsGroups.times"
                  :key="stat.id"
                  :text="GUIDE_PANE_STATS[stat.id]"
                >
                  <component
                    :is="statIcon(stat, statsRow.state)"
                    class="guide__stat-icon"
                    :class="`tone--${stat.tone}`"
                    aria-hidden="true"
                  />
                  <b>{{ stat.label }}</b>
                </GuideLine>
              </GuideBox>
              <GuideBox :head="GUIDE_OPENED_BOXES.counts.head">
                <GuideLine
                  v-for="stat in statsGroups.counts"
                  :key="stat.id"
                  :text="GUIDE_PANE_STATS[stat.id]"
                >
                  <component
                    :is="statIcon(stat, statsRow.state)"
                    class="guide__stat-icon"
                    :class="`tone--${stat.tone}`"
                    aria-hidden="true"
                  />
                  <b>{{ stat.label }}</b>
                </GuideLine>
              </GuideBox>
            </div>
          </template>

          <template v-else-if="section.id === 'stats'">
            <div class="guide__cards">
              <GuideBox
                v-for="box in GUIDE_WORK_BOXES"
                :key="box.head"
                :head="box.head"
                :foot="box.foot"
              >
                <GuideLine v-for="id in box.stats" :key="id" :text="GUIDE_WORK_STATS[id]">
                  <component
                    :is="WORK_STAT_ICONS[id]"
                    class="guide__stat-icon"
                    :class="`tone--${WORK_STATS[id].tone}`"
                    aria-hidden="true"
                  />
                  <b>{{ WORK_STATS[id].label }}</b>
                </GuideLine>
              </GuideBox>
            </div>
          </template>
        </section>
      </div>
    </div>
  </main>
</template>

<style scoped>
.guide {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  height: 100%;
  background: var(--bg-1);
}

.guide__scroll {
  flex: 1;
  min-height: 0;
}

.guide__scroll > .jump {
  top: 0;
  margin: 0;
  padding: 7px 12px;
}

.guide__body {
  box-sizing: content-box;
  max-width: 1120px;
  padding: 0 20px 40px;
  container: guide / inline-size;
}

.guide__section {
  min-width: 0;
}

.guide__heading {
  margin: 26px 0 4px;
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
}

.guide__intro {
  max-width: 76ch;
  margin: 0 0 12px;
  font-size: var(--fs-12);
  line-height: 1.5;
  color: var(--text-mute);
}

.guide__cards {
  display: grid;
  gap: 10px;
  align-items: start;
}

.guide__column {
  display: grid;
  gap: 10px;
  align-content: start;
  min-width: 0;
}

@container guide (width >= 720px) {
  .guide__cards {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.guide__signals {
  display: grid;
  gap: 10px;
  align-items: start;
}

@container guide (width >= 620px) {
  .guide__signals {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .guide__threads {
    grid-column: 1;
    grid-row: 1;
  }

  .guide__reviewers {
    grid-column: 2;
    grid-row: 1;
  }

  .guide__checks {
    grid-column: 1;
    grid-row: 2;
  }
}

@container guide (width >= 940px) {
  .guide__signals {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }

  .guide__reviewers {
    grid-column: 2;
    grid-row: 1;
  }

  .guide__checks {
    grid-column: 3;
    grid-row: 1;
  }
}

.guide__eye {
  flex: none;
  width: 16px;
  height: 16px;
  color: var(--text-faint);
}

.new-icon {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.new-icon__logo {
  flex: none;
  width: 1em;
  height: 1em;
}

.new-count {
  margin-left: 0;
}

.guide__colours {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
  gap: 4px 20px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.guide__colour {
  display: grid;
  grid-template-columns: 14px minmax(0, 1fr);
  gap: 10px;
  padding: 6px 0;
  font-size: var(--fs-12);
  line-height: 18px;
  color: var(--text-mute);
}

.guide__colour b {
  display: block;
  font-weight: 600;
  color: var(--text-strong);
}

.guide__swatch {
  width: 14px;
  height: 14px;
  margin-top: 2px;
  border-radius: 4px;
  background: var(--tone);
}

.guide__stat-icon {
  flex: none;
  width: 16px;
  height: 16px;
  stroke-width: 2.25;
  color: var(--tone);
}
</style>
