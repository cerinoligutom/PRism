<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onUpdated, ref } from "vue";
import { ExternalLink } from "@lucide/vue";

import type { Ask, PullRequestKey, Row } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismEmpty from "@/components/ui/PRismEmpty.vue";
import PRismMark from "@/components/ui/PRismMark.vue";
import PRismRing from "@/components/ui/PRismRing.vue";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useOpenLink } from "@/composables/useOpenLink";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { useRowActions } from "@/composables/useRowActions";
import { moveFocus } from "@/lib/focus";
import { keyText } from "@/lib/keys";
import { formatNumber } from "@/lib/format";
import { waitingText as waitingRowText } from "@/lib/signals";
import { askItemsForDetail, groupThreads } from "@/lib/pullRequestAsks";
import { buildTimeline } from "@/lib/pullRequestTimeline";
import PaneBlock from "./PaneBlock.vue";
import WaitingLine from "@/components/signals/WaitingLine.vue";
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
const { openLink } = useOpenLink();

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
const errorTitle = computed<string>(() =>
  error.value === "not_found"
    ? "PRism doesn't have this pull request any more"
    : "This pull request didn't load",
);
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
const waiting = computed(() => {
  const row = shownRow.value;
  return row === null ? null : waitingRowText(row);
});
const needsYouItems = computed(() =>
  askItemsForDetail(detail.value, currentAsks.value),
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

function openErrorUrl(): void {
  if (errorUrl.value !== null) void openLink(errorUrl.value);
}

async function onDone(askKey: string): Promise<void> {
  const ok = await inbox.markDone(props.pullRequest, [askKey]);
  if (!ok) return;
  moveFocus(scrollEl.value, { preventScroll: true });
}

function onRetry(): void {
  // The button goes with the message, so the focus moves to what comes in its place.
  moveFocus(scrollEl.value, { preventScroll: true });
  void retry();
}

function onArchive(): void {
  void rowActions.archiveRow(props.pullRequest, archived.value);
}

function closePane(): void {
  void open.closeAndRestoreFocus();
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

      <PaneStats
        v-if="shownRow !== null"
        :row="shownRow"
        :stats="detail?.stats ?? null"
        :now="now"
      />

      <PRismEmpty
        v-if="error !== null"
        class="pane-error"
        role="alert"
        :title="errorTitle"
      >
        <PRismButton
          v-if="error === 'not_found' && errorUrl !== null"
          @click="openErrorUrl"
        >
          Open on GitHub
          <ExternalLink class="icon icon--xs" aria-hidden="true" />
        </PRismButton>
        <PRismButton v-else-if="error === 'failed'" @click="onRetry">
          Try again
        </PRismButton>
      </PRismEmpty>

      <template v-else-if="detail !== null">
        <nav class="jump" aria-label="Parts of this pull request">
          <a
            v-for="link in jumpLinks"
            :key="link.id"
            :href="`#${link.id}`"
            :class="{ on: activeSection === link.id }"
            :aria-current="activeSection === link.id ? 'location' : undefined"
            :aria-label="link.ariaLabel ?? undefined"
            @click.prevent="scrollToSection(link.id)"
          >
            {{ link.label }}
            <PRismMark v-if="link.mark === 'stop'" kind="stop" :size="12" />
            <PRismRing
              v-else-if="link.mark === 'running'"
              :done="detail.row.checks.passed + detail.row.checks.failed"
              :total="detail.row.checks.total"
              :size="12"
            />
            <span
              v-if="link.count !== null && link.count > 0"
              class="n"
              :class="{
                'n--you': link.mark === 'you',
                'n--stop': link.id === 'checks' && link.mark === 'stop',
              }"
            >{{ formatNumber(link.count) }}</span>
          </a>
        </nav>

        <div class="detail__columns">
          <div class="detail__main">
            <PaneBlock
              v-if="needsYouItems.length > 0"
              id="needs-you"
              data-jump-section="needs-you"
              heading-id="needs-you-title"
              label="Needs you"
              :count="needsYouItems.length"
            >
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
                    v-else
                    :ask="item.ask"
                    :row="detail.row"
                    :stream="detail.stream"
                    :now="now"
                    :data-ask-key="item.askKey"
                    :class="{ 'notice--flash': flashAskKey === item.askKey }"
                    @jump="scrollToSection"
                  />
                </template>
              </div>
            </PaneBlock>

            <template v-else-if="waiting !== null && shownRow !== null">
              <div class="waiting-block">
                <WaitingLine :row="shownRow" :now="now" wrap :active="true" />
              </div>
            </template>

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
            <ChecksBlock v-if="detail.checks.length > 0" :checks="detail.checks" :counts="detail.row.checks" :now="now" />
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
  flex: 1;
  min-height: 0;
  padding: 18px calc(20px - var(--bar)) 40px 20px;
}

.detail__scroll:focus {
  outline: none;
}

.detail__scroll:focus-visible {
  outline: none;
}

.detail__scroll:has(> .pane-error) {
  display: flex;
  flex-direction: column;
}

/* The jump links cover the top 41px, so nothing that gets the focus hides below them. */
.detail__scroll:has(> .jump) {
  scroll-padding-top: 49px;
}

.jump {
  position: sticky;
  top: -18px;
  z-index: 3;
  display: flex;
  gap: 2px;
  margin: 16px calc(var(--bar) - 20px) 0 -20px;
  padding: 7px calc(12px - var(--bar)) 7px 12px;
  background: var(--bg-1);
  border-bottom: 1px solid var(--border-1);
  overflow-x: auto;
}

.jump::-webkit-scrollbar { display: none; }

.jump a {
  display: inline-flex;
  align-items: center;
  gap: 5px;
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
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  font-weight: 500;
  color: var(--text-faint);
}

.jump .n--you {
  color: var(--accent-strong);
  font-weight: 700;
}

.jump .n--stop {
  color: var(--danger);
  font-weight: 700;
}

.detail__columns {
  display: block;
}

.detail__main,
.detail__side {
  min-width: 0;
}

@container detail (width < 539px) {
  .jump {
    gap: 0;
    padding-inline: 14px calc(14px - var(--bar));
  }

  .jump a {
    padding-inline: 6px;
  }
}

@container detail (width >= 859px) {
  .detail__columns {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 290px;
    gap: 28px;
  }
}

.needs-you__list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}

.waiting-block {
  margin-top: 22px;
}

:deep(.thread--flash),
:deep(.notice--flash) {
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
  :deep(.thread--flash),
  :deep(.notice--flash) {
    animation: none;
    outline: 2px solid var(--accent);
  }

  .jump a {
    transition: none;
  }
}
</style>
