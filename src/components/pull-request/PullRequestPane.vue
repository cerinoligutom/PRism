<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onUpdated, ref } from "vue";
import { ExternalLink } from "@lucide/vue";

import type { Ask, PullRequestKey, Row } from "@/api/types";
import AskIcon from "@/components/ui/AskIcon.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { useRowActions } from "@/composables/useRowActions";
import { waitingLine } from "@/lib/asks";
import { keyText } from "@/lib/keys";
import {
  askItemsForDetail,
  groupThreads,
  type DoneAskEntry,
} from "@/lib/pullRequestAsks";
import { buildTimeline } from "@/lib/pullRequestTimeline";
import { useInboxStore } from "@/stores/inbox";
import ChecksBlock from "./ChecksBlock.vue";
import DiscussionAskCard from "./DiscussionAskCard.vue";
import DiscussionBlock from "./DiscussionBlock.vue";
import NoticeCard from "./NoticeCard.vue";
import PaneBar from "./PaneBar.vue";
import PaneIdentity from "./PaneIdentity.vue";
import PaneSkeleton from "./PaneSkeleton.vue";
import PaneStats from "./PaneStats.vue";
import ReviewersBlock from "./ReviewersBlock.vue";
import ThreadCard from "./ThreadCard.vue";
import ThreadsPart from "./ThreadsPart.vue";
import TimelineBlock from "./TimelineBlock.vue";
import { openExternal } from "./openExternal";
import { usePaneDetail } from "./usePaneDetail";
import { usePaneScroll } from "./usePaneScroll";
import { usePaneSeen } from "./usePaneSeen";

const props = defineProps<{
  pullRequest: PullRequestKey;
  /** The ask it was opened at. */
  ask: string | null;
  /** From the list. Null when it isn't in the inbox, for example in the archive. */
  row: Row | null;
}>();

const inbox = useInboxStore();
const open = useOpenPullRequest();
const rowActions = useRowActions();
const now = useNowSeconds();

const doneEntries = ref<ReadonlyMap<string, DoneAskEntry>>(new Map());
const flashAskKey = ref<string | null>(null);
const scrollEl = ref<HTMLElement | null>(null);

let flashTimer: number | null = null;
let initialScrollDone = false;

const { detail, error, showSkeleton, shownRow, newCommentIds, retry } = usePaneDetail({
  getKey: () => props.pullRequest,
  getRow: () => props.row,
  onLoaded: handleLoaded,
});

const archived = computed<boolean>(
  () => shownRow.value !== null && shownRow.value.archived_at !== null,
);
const errorUrl = computed<string | null>(() => shownRow.value?.url ?? null);
const scrollLabel = computed<string>(() => shownRow.value?.title ?? "Pull request");
const currentAsks = computed<readonly Ask[]>(() => shownRow.value?.asks ?? []);

const threadGroups = computed(() =>
  detail.value === null ? { open: [], resolved: [] } : groupThreads(detail.value.threads),
);
const openThreads = computed(() => threadGroups.value.open);
const resolvedThreads = computed(() => threadGroups.value.resolved);
const hasDiscussion = computed<boolean>(() => {
  const value = detail.value;
  return value !== null && (value.description.trim() !== "" || value.stream.length > 0);
});
const timelineLines = computed(() =>
  detail.value === null ? [] : buildTimeline(detail.value),
);
const reviewers = computed(() => shownRow.value?.reviewers ?? []);
const waitingLines = computed<readonly string[]>(() => {
  const row = shownRow.value;
  if (row === null || row.waiting.length === 0) return [];
  return row.waiting.map((item) =>
    waitingLine(item, { now: now.value, author: row.author?.login ?? null }).label,
  );
});
const waitingText = computed<string>(() => waitingLines.value.join(" \u00b7 "));
const needsYouItems = computed(() =>
  askItemsForDetail(detail.value, currentAsks.value, doneEntries.value),
);

const {
  jumpLinks,
  activeSection,
  updateActiveSection,
  onPaneScroll,
  scrollToSection,
  scrollToOffset,
  jumpHeight,
  cancelProgrammaticScroll,
} = usePaneScroll({
  getContainer: () => scrollEl.value,
  getDetail: () => detail.value,
  getRow: () => shownRow.value,
  getNeedsYouCount: () => needsYouItems.value.length,
  getTimelineCount: () => timelineLines.value.length,
});

const seen = usePaneSeen({
  getKey: () => props.pullRequest,
  getAsks: () => shownRow.value?.asks ?? [],
  markSeen: (key, asks) => inbox.markSeen(key, asks),
  getRoot: () => scrollEl.value,
});

function handleLoaded(): void {
  if (!initialScrollDone && props.ask === null) initialScrollDone = true;
  if (!initialScrollDone && props.ask !== null) void scrollToInitialAsk();
  void nextTick(() => {
    syncSeenTargets();
    updateActiveSection();
  });
}

function syncSeenTargets(): void {
  const root = scrollEl.value;
  if (root === null) return;
  const targets = new Map<string, Element>();
  for (const el of root.querySelectorAll<HTMLElement>("[data-seen-for]")) {
    const key = el.dataset.seenFor;
    if (key !== undefined && key !== "" && !targets.has(key)) targets.set(key, el);
  }
  seen.setTargets(targets);
}

async function scrollToInitialAsk(): Promise<void> {
  if (initialScrollDone || props.ask === null) return;
  await nextTick();
  const container = scrollEl.value;
  if (container === null || detail.value === null) return;
  const cards = Array.from(container.querySelectorAll<HTMLElement>("[data-ask-key]"));
  const card = cards.find((el) => el.dataset.askKey === props.ask);
  if (card === undefined) return;
  initialScrollDone = true;
  const containerRect = container.getBoundingClientRect();
  const cardRect = card.getBoundingClientRect();
  const jump = container.querySelector<HTMLElement>(".jump");
  const visibleTop =
    jump === null ? containerRect.top : Math.max(containerRect.top, jump.getBoundingClientRect().bottom);
  const fullyVisible = cardRect.top >= visibleTop && cardRect.bottom <= containerRect.bottom;
  if (!fullyVisible) {
    const section = card.closest<HTMLElement>("[data-jump-section]");
    const sectionId = section?.dataset.jumpSection ?? null;
    const firstCard = section?.querySelector<HTMLElement>("[data-ask-key]");
    if (sectionId !== null && firstCard === card) {
      scrollToSection(sectionId);
    } else {
      const top =
        cardRect.top - containerRect.top + container.scrollTop - jumpHeight() - 12;
      scrollToOffset(top);
    }
  }
  flashAskKey.value = props.ask;
  if (flashTimer !== null) window.clearTimeout(flashTimer);
  flashTimer = window.setTimeout(() => {
    flashTimer = null;
    flashAskKey.value = null;
  }, 1600);
}

async function onDone(askKey: string): Promise<void> {
  const index = currentAsks.value.findIndex((ask) => ask.key === askKey);
  const ask = currentAsks.value[index];
  if (ask === undefined) return;
  const ok = await inbox.markDone(props.pullRequest, [askKey]);
  if (!ok) return;
  const next = new Map(doneEntries.value);
  next.set(askKey, { index, ask });
  doneEntries.value = next;
}

async function onUndo(askKey: string): Promise<void> {
  const entry = doneEntries.value.get(askKey);
  const ok = await inbox.undoDone(props.pullRequest, [askKey]);
  if (!ok) return;
  const next = new Map(doneEntries.value);
  next.delete(askKey);
  doneEntries.value = next;
  const current = detail.value;
  if (
    entry !== undefined &&
    current !== null &&
    !current.row.asks.some((ask) => ask.key === askKey)
  ) {
    const asks = [...current.row.asks];
    asks.splice(Math.min(entry.index, asks.length), 0, entry.ask);
    detail.value = { ...current, row: { ...current.row, asks } };
  }
}

function onArchive(): void {
  void rowActions.archiveRow(props.pullRequest, archived.value);
}

function closePane(): void {
  void open.close();
}

onUpdated(() => {
  syncSeenTargets();
  updateActiveSection();
});

onBeforeUnmount(() => {
  if (flashTimer !== null) {
    window.clearTimeout(flashTimer);
    flashTimer = null;
  }
});
</script>

<template>
  <aside
    class="detail"
    aria-label="Pull request"
    :data-row-key="keyText(props.pullRequest)"
    :data-row-url="shownRow?.url ?? null"
  >
    <PaneBar
      :row="shownRow"
      :archived="archived"
      @archive="onArchive"
      @close="closePane"
    />

    <div
      ref="scrollEl"
      class="detail__scroll scroll"
      role="region"
      :aria-label="scrollLabel"
      tabindex="0"
      data-pane-scroll
      @scroll.passive="onPaneScroll"
      @wheel.passive="cancelProgrammaticScroll"
      @touchmove.passive="cancelProgrammaticScroll"
    >
      <PaneIdentity v-if="shownRow !== null" :row="shownRow" :now="now" />

      <div v-if="error !== null" class="pane-error" role="alert">
        <p class="pane-error__text">
          {{ error === "not_found" ? "PRism doesn't have this pull request any more." : "This didn't load." }}
        </p>
        <PRismButton
          v-if="error === 'not_found' && errorUrl !== null"
          size="sm"
          @click="openExternal(errorUrl)"
        >
          Open on GitHub
          <ExternalLink class="icon icon--xs" aria-hidden="true" />
        </PRismButton>
        <PRismButton v-else-if="error === 'failed'" size="sm" @click="retry">
          Try again
        </PRismButton>
      </div>

      <template v-else-if="detail !== null">
        <PaneStats :stats="detail.stats" :now="now" />

        <nav class="jump" aria-label="Parts of this pull request">
          <a
            v-for="link in jumpLinks"
            :key="link.id"
            :href="`#${link.id}`"
            :class="{ on: activeSection === link.id }"
            :aria-current="activeSection === link.id ? 'location' : undefined"
            @click.prevent="scrollToSection(link.id)"
          >
            {{ link.label }}<span v-if="link.count !== null && link.count > 0" class="n">{{ link.count }}</span>
          </a>
        </nav>

        <div class="detail__columns">
          <div class="detail__main">
            <section
              v-if="needsYouItems.length > 0"
              id="needs-you"
              data-jump-section="needs-you"
              class="block"
              aria-labelledby="needs-you-title"
            >
              <h3 id="needs-you-title" class="block__head">
                Needs you
                <span class="section__count">{{ needsYouItems.length }}</span>
              </h3>
              <div class="needs-you__list">
                <template v-for="item in needsYouItems" :key="item.key">
                  <ThreadCard
                    v-if="item.kind === 'thread'"
                    :thread="item.thread"
                    :ask="item.ask"
                    :now="now"
                    :new-comment-ids="newCommentIds"
                    :seen-for="item.askKey"
                    :data-ask-key="item.askKey"
                    :class="{ 'thread--flash': flashAskKey === item.askKey }"
                    @done="onDone"
                  />
                  <DiscussionAskCard
                    v-else-if="item.kind === 'discussion'"
                    :ask="item.ask"
                    :detail="detail"
                    :row="detail.row"
                    :now="now"
                    :new-comment-ids="newCommentIds"
                    :data-ask-key="item.askKey"
                    :class="{ 'thread--flash': flashAskKey === item.askKey }"
                    @done="onDone"
                    @jump="scrollToSection"
                  />
                  <NoticeCard
                    v-else-if="item.kind === 'notice'"
                    :ask="item.ask"
                    :row="detail.row"
                    :stream="detail.stream"
                    :now="now"
                    :data-ask-key="item.askKey"
                    :class="{ 'notice--flash': flashAskKey === item.askKey }"
                    @jump="scrollToSection"
                  />
                  <div v-else class="done-line" role="status">
                    <span>Done.</span>
                    <button type="button" class="done-line__undo" @click="onUndo(item.askKey)">
                      Undo
                    </button>
                  </div>
                </template>
              </div>
            </section>

            <section
              v-else-if="waitingLines.length > 0"
              class="block waiting-block"
              aria-label="Waiting"
            >
              <div class="waiting">
                <AskIcon name="hourglass" class="waiting__icon" />
                <span>{{ waitingText }}</span>
              </div>
            </section>

            <ThreadsPart
              v-if="openThreads.length > 0 || resolvedThreads.length > 0"
              :open-threads="openThreads"
              :resolved-threads="resolvedThreads"
              :now="now"
              :new-comment-ids="newCommentIds"
            />

            <DiscussionBlock
              v-if="hasDiscussion"
              :detail="detail"
              :row="detail.row"
              :now="now"
              :new-comment-ids="newCommentIds"
            />
          </div>

          <div class="detail__side">
            <ReviewersBlock v-if="reviewers.length > 0" :reviewers="reviewers" :now="now" />
            <ChecksBlock v-if="detail.checks.length > 0" :checks="detail.checks" :now="now" />
            <TimelineBlock v-if="timelineLines.length > 0" :lines="timelineLines" :now="now" />
          </div>
        </div>
      </template>

      <PaneSkeleton v-else-if="showSkeleton" :with-identity="shownRow === null" />
    </div>
  </aside>
</template>

<style scoped>
.detail {
  position: relative;
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  border-left: 1px solid var(--border-2);
  background: var(--bg-1);
  container: detail / inline-size;
}

.detail:has(.detail__scroll:focus-visible)::after {
  content: "";
  position: absolute;
  top: 52px;
  left: 0;
  right: 0;
  height: 2px;
  background: var(--accent);
  pointer-events: none;
  z-index: 4;
}

.detail__scroll {
  overflow: auto;
  flex: 1;
  min-height: 0;
  padding: 18px 20px 40px;
}

.detail__scroll:focus {
  outline: none;
}

.detail__scroll:focus-visible {
  outline: none;
}

.pane-error {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
  margin-top: 22px;
  padding: 14px 16px;
  border: 1px solid var(--border-2);
  border-radius: var(--r-3);
  background: var(--bg-2);
}

.pane-error__text {
  font-size: var(--fs-13);
  color: var(--text);
}

.jump {
  position: sticky;
  top: -18px;
  z-index: 3;
  display: flex;
  gap: 2px;
  margin: 16px -20px 0;
  padding: 7px 14px;
  background: var(--bg-1);
  border-bottom: 1px solid var(--border-1);
  overflow-x: auto;
}

.jump a {
  padding: 4px 8px;
  border-radius: var(--r-2);
  font-size: var(--fs-11);
  color: var(--text-mute);
  white-space: nowrap;
  text-decoration: none;
  cursor: pointer;
}

.jump a:hover {
  background: var(--bg-3);
}

.jump a.on {
  background: var(--bg-3);
  color: var(--text-strong);
}

.jump .n {
  font: 500 var(--fs-10) var(--font-mono);
  color: var(--text-faint);
  margin-left: 3px;
}

.detail__columns {
  display: block;
}

.detail__main,
.detail__side {
  min-width: 0;
}

@container detail (width >= 860px) {
  .detail__columns {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 290px;
    gap: 28px;
  }
}

.block {
  margin-top: 22px;
  min-width: 0;
}

.block__head {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0 0 9px;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
}

.block__head .section__count {
  font: 500 var(--fs-10)/1 var(--font-mono);
  color: var(--text-faint);
}

.needs-you__list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}

.done-line {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 10px 12px;
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  background: var(--bg-2);
  font-size: var(--fs-12);
  color: var(--text-mute);
}

.done-line__undo {
  padding: 0;
  border: 0;
  background: none;
  color: var(--accent-strong);
  font: 600 var(--fs-12) var(--font-sans);
  cursor: pointer;
}

.done-line__undo:hover {
  text-decoration: underline;
}

.waiting-block {
  margin-top: 22px;
}

.waiting {
  display: flex;
  align-items: center;
  gap: 7px;
  min-height: 23px;
  font-size: var(--fs-11);
  color: var(--text-faint);
  min-width: 0;
}

.waiting__icon {
  color: var(--text-faint);
}

.thread--flash,
.notice--flash {
  animation: pane-flash 1.6s ease-out;
}

@keyframes pane-flash {
  0% {
    box-shadow: 0 0 0 2px var(--accent);
  }
  100% {
    box-shadow: 0 0 0 0 transparent;
  }
}

@media (prefers-reduced-motion: reduce) {
  .thread--flash,
  .notice--flash {
    animation: none;
    outline: 2px solid var(--accent);
  }

  .jump a {
    transition: none;
  }
}
</style>
