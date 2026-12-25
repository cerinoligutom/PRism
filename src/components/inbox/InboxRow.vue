<script setup lang="ts">
import { computed, ref, useTemplateRef, watch } from "vue";

import type { PullRequestKey, Row } from "@/api/types";
import InboxAsk from "@/components/inbox/InboxAsk.vue";
import InboxRowActions from "@/components/inbox/InboxRowActions.vue";
import RowSignals from "@/components/inbox/RowSignals.vue";
import WaitingLine from "@/components/signals/WaitingLine.vue";
import PRismLabel from "@/components/ui/PRismLabel.vue";
import PRismLines from "@/components/ui/PRismLines.vue";
import PRismStanding from "@/components/ui/PRismStanding.vue";
import PRismState from "@/components/ui/PRismState.vue";
import PRismTitle from "@/components/ui/PRismTitle.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useRowHover } from "@/composables/useRowHover";
import { formatExactTime, formatFiles, formatRelativeAgo } from "@/lib/format";
import { keyText } from "@/lib/keys";
import { unravelUrl } from "@/lib/links";
import { authorName } from "@/lib/names";
import { standing, stateKind, type Standing } from "@/lib/signals";
import { DOT_TIP, stateTip } from "@/lib/tips";
import { plainTitle } from "@/lib/title";

const props = withDefaults(
  defineProps<{
    row: Row;
    now: number;
    open: boolean;
    compact: boolean;
    archived?: boolean;
  }>(),
  { archived: false },
);

const emit = defineEmits<{
  open: [key: PullRequestKey];
  "open-ask": [key: PullRequestKey, askKey: string];
  "open-url": [url: string];
  archive: [key: PullRequestKey];
  "take-out": [key: PullRequestKey];
}>();

const actionsUnravel = computed(() => unravelUrl(props.row));
const { hovered, onMouseenter, onMouseleave } = useRowHover();
const focused = ref(false);
const active = computed(() => hovered.value || focused.value);

const titleLink = useTemplateRef<HTMLElement>("titleLink");
/** Only a title without enough room needs a tooltip. */
const isTitleCut = ref(false);
watch(active, () => {
  const link = titleLink.value;
  isTitleCut.value = link !== null && link.scrollWidth > link.clientWidth;
});

const state = computed<Standing>(() => standing(props.row, props.now));
const kind = computed(() => stateKind(props.row));
const author = computed(() => authorName(props.row));

const shownAsks = computed(() => props.row.asks.slice(0, props.compact ? 1 : 2));
const moreCount = computed(() => Math.max(0, props.row.asks.length - shownAsks.value.length));
const hasWaiting = computed(
  () => props.row.waiting.length > 0 || props.row.section === "waiting",
);
const showLines = computed(
  () =>
    !props.archived &&
    (shownAsks.value.length > 0 ||
      (props.row.asks.length === 0 && hasWaiting.value)),
);

const titleLabel = computed(() => {
  const title = plainTitle(props.row.title);
  return props.row.is_new ? `${title}, new` : title;
});

const archivedTimeText = computed(
  () => `archived ${formatRelativeAgo(props.row.archived_at, props.now)}`,
);
const archivedTooltip = computed(() =>
  formatExactTime(props.row.archived_at ?? props.row.updated_at),
);
const openedTooltip = computed(() => formatExactTime(props.row.opened_at));
const openedText = computed(
  () => `opened ${formatRelativeAgo(props.row.opened_at, props.now)}`,
);

function onRowClick(event: MouseEvent): void {
  if (event.metaKey || event.ctrlKey) {
    event.preventDefault();
    emit("open-url", props.row.url);
    return;
  }
  emit("open", props.row.key);
}

function onRowAuxClick(event: MouseEvent): void {
  event.preventDefault();
  emit("open-url", props.row.url);
}

function onAskOpen(askKey: string): void {
  emit("open-ask", props.row.key, askKey);
}

function onOpenUrl(url: string): void {
  emit("open-url", url);
}

function onMoreClick(event: MouseEvent): void {
  event.stopPropagation();
  if (event.metaKey || event.ctrlKey) {
    event.preventDefault();
    emit("open-url", props.row.url);
    return;
  }
  emit("open", props.row.key);
}

/** A click also puts the focus on a title on Windows and Linux. The pointer has the buttons then. */
function onFocusIn(event: FocusEvent): void {
  focused.value = event.target instanceof HTMLElement && event.target.matches(":focus-visible");
}

function onFocusOut(event: FocusEvent): void {
  const current = event.currentTarget;
  const next = event.relatedTarget;
  if (current instanceof HTMLElement && next instanceof Node && current.contains(next)) {
    return;
  }
  focused.value = false;
}
</script>

<template>
  <article
    class="row"
    :class="{ 'row--new': props.row.is_new, 'row--open': props.open, 'row--active': active }"
    :data-row-key="keyText(props.row.key)"
    :data-row-url="props.row.url"
    @mouseenter="onMouseenter"
    @mouseleave="onMouseleave"
    @focusin="onFocusIn"
    @focusout="onFocusOut"
    @click="onRowClick"
    @auxclick.middle="onRowAuxClick"
  >
    <PRismTooltip
      v-bind="DOT_TIP"
      side="left"
      :disabled="!active || !props.row.is_new"
      :as-child="true"
    >
      <span class="row__dot" :class="{ 'new-dot': props.row.is_new }" aria-hidden="true"></span>
    </PRismTooltip>
    <PRismTooltip v-bind="stateTip(kind)" side="left" :disabled="!active" :as-child="true">
      <PRismState class="row__state" :kind="kind" />
    </PRismTooltip>

    <div class="row__main">
      <div class="row__title">
        <a
          ref="titleLink"
          class="row__title-link"
          data-row-title
          :href="props.row.url"
          :aria-label="titleLabel"
          :aria-current="props.open ? 'true' : undefined"
          @click.prevent
        >
          <PRismTooltip
            :text="plainTitle(props.row.title)"
            align="start"
            :disabled="!active || !isTitleCut"
            :as-child="true"
          >
            <span><PRismTitle :title="props.row.title" /></span>
          </PRismTooltip>
        </a>
        <span v-if="props.row.labels.length > 0" class="row__labels">
          <span class="row__labels__guard" aria-hidden="true"></span>
          <PRismLabel
            v-for="(label, index) in props.row.labels"
            :key="`${label.name}:${index}`"
            :name="label.name"
            :color="label.color"
          />
        </span>
      </div>
      <div class="row__meta">
        <span class="row__standing">
          <PRismStanding
            :standing="state"
            :now="props.now"
            :active="active"
            :tip-side="props.compact ? 'top' : 'left'"
          />
        </span>
        <span class="row__meta__parts">
          <span class="row__meta__part row__meta__repo">
            <b><span class="row__owner">{{ props.row.owner }}/</span>{{ props.row.repo }}</b>
            <span class="row__number">#{{ props.row.number }}</span>
          </span>
          <span class="row__meta__part row__meta__author">
            <span class="row__author"><span aria-hidden="true">&middot;&ensp;</span>{{ author }}</span>
          </span>
          <span
            class="row__meta__part row__meta__opened"
            :class="{ 'row__meta__opened--archived': props.archived }"
          >
            <PRismTooltip
              v-if="props.archived"
              :text="archivedTooltip"
              :disabled="!active"
              :as-child="true"
            >
              <span><span aria-hidden="true">&middot;&ensp;</span>{{ archivedTimeText }}</span>
            </PRismTooltip>
            <PRismTooltip v-else :text="openedTooltip" :disabled="!active" :as-child="true">
              <span><span aria-hidden="true">&middot;&ensp;</span>{{ openedText }}</span>
            </PRismTooltip>
          </span>
          <span class="row__meta__part row__meta__size">
            <span aria-hidden="true">&middot;&ensp;</span>
            <PRismLines
              :added="props.row.additions"
              :removed="props.row.deletions"
              :active="active"
            />
            <span class="row__meta__files">{{ formatFiles(props.row.changed_files) }}</span>
          </span>
        </span>
      </div>
    </div>

    <RowSignals :row="props.row" :now="props.now" :active="active" />

    <div v-if="showLines" class="row__asks" :class="{ 'row__asks--compact': props.compact }">
      <InboxAsk
        v-for="ask in shownAsks"
        :key="ask.key"
        :ask="ask"
        :base-branch="props.row.base_branch"
        :now="props.now"
        :active="active"
        @open="onAskOpen"
        @open-url="onOpenUrl"
      />
      <button
        v-if="moreCount > 0 && props.compact"
        type="button"
        class="ask__more-inline"
        @click="onMoreClick"
        @auxclick.middle.stop.prevent="onOpenUrl(props.row.url)"
      >
        {{ moreCount }} more
      </button>
      <button
        v-if="moreCount > 0 && !props.compact"
        type="button"
        class="ask ask__more"
        @click="onMoreClick"
        @auxclick.middle.stop.prevent="onOpenUrl(props.row.url)"
      >
        {{ moreCount }} more
      </button>
      <WaitingLine
        v-if="props.row.asks.length === 0"
        :row="props.row"
        :now="props.now"
        :active="active"
      />
    </div>

    <InboxRowActions
      v-if="active"
      :row-key="props.row.key"
      :url="props.row.url"
      :unravel="actionsUnravel"
      :archived="props.archived"
      @open-url="onOpenUrl"
      @archive="emit('archive', $event)"
      @take-out="emit('take-out', $event)"
    />
  </article>
</template>

<style scoped>
.row {
  --slot-threads: 132px;
  --slot-reviewers: 112px;
  --slot-checks: 70px;
  --slot-gap: 20px;
  --surface: var(--bg-1);
  position: relative;
  display: grid;
  grid-template-columns: 8px 16px minmax(0, 1fr) auto;
  column-gap: 10px;
  padding: 9px calc(16px - var(--bar)) 10px 12px;
  border-bottom: 1px solid var(--border-1);
  content-visibility: auto;
  contain-intrinsic-size: auto 91px;
  cursor: pointer;
}

.row:hover {
  background: var(--bg-2);
  --surface: var(--bg-2);
}

.row--open,
.row--open:hover {
  background: var(--bg-3);
  --surface: var(--bg-3);
}

.row--open::before {
  content: "";
  position: absolute;
  inset: 0 auto 0 0;
  width: 2px;
  background: var(--accent);
}

.row__dot {
  margin-top: 7px;
}

.row__state { margin-top: 2px; }

.row__main {
  min-width: 0;
}

.row__title {
  display: flex;
  align-items: baseline;
  gap: 8px;
  min-width: 0;
  height: 21px;
}

.row--active .row__title {
  padding-right: 88px;
}

.row__title-link {
  flex: 0 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: var(--fs-13);
  font-weight: 500;
  color: var(--text-strong);
  text-decoration: none;
}

.row--new .row__title-link {
  font-weight: 600;
}

.row__labels {
  display: flex;
  flex-wrap: wrap;
  align-content: flex-start;
  /* From zero, so that the title never gives up a fraction of a pixel to them. */
  flex: 1 1 0;
  min-width: 0;
  height: 17px;
  overflow: hidden;
  align-self: center;
}

.row__labels__guard {
  flex: 0 0 0;
  width: 0;
  height: 17px;
}

.row__labels .label {
  max-width: 160px;
}

.row__labels .label + .label {
  margin-left: 8px;
}

.row__meta {
  display: flex;
  align-items: center;
  gap: 7px;
  margin-top: 2px;
  min-width: 0;
  height: 18px;
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
  white-space: nowrap;
  overflow: hidden;
}

.row__meta__parts {
  display: flex;
  flex-wrap: wrap;
  align-content: flex-start;
  align-items: center;
  gap: 0 7px;
  flex: 1 1 auto;
  min-width: 0;
  height: 18px;
  line-height: 18px;
  overflow: hidden;
}

.row__standing {
  display: flex;
  align-items: center;
  flex: none;
}

.row__meta__part {
  flex: none;
  white-space: nowrap;
}

.row__meta__repo {
  flex: 0 0 auto;
  display: inline-flex;
  align-items: baseline;
  gap: 6px;
  max-width: 100%;
  min-width: 0;
  overflow: hidden;
}

.row__meta__repo b {
  flex: 0 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-weight: 500;
  color: var(--text-mute);
}

.row__number { flex: none; }

.row__meta__size {
  display: inline-flex;
  align-items: center;
}

.row__meta__files {
  margin-left: 7px;
}

.row__signals {
  display: grid;
  grid-template-columns: var(--slot-threads) var(--slot-reviewers) var(--slot-checks);
  column-gap: var(--slot-gap);
  align-items: center;
  align-self: start;
  height: 21px;
}

.row__asks {
  display: flex;
  flex-direction: column;
  margin-top: 5px;
  grid-column: 3 / -1;
  min-width: 0;
}

.row__asks--compact {
  flex-direction: row;
  align-items: center;
  gap: 8px;
  margin-top: 0;
}

.ask__more {
  display: flex;
  align-items: center;
  align-self: flex-start;
  height: 21px;
  margin-left: -6px;
  padding: 0 6px 0 30px;
  border: 0;
  border-radius: var(--r-2);
  background: none;
  font-family: var(--font-sans);
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
  text-align: left;
  cursor: pointer;
}

.ask__more:hover { background: var(--bg-4); }

.ask__more-inline {
  flex: none;
  height: 22px;
  padding: 0 6px;
  border: 0;
  border-radius: var(--r-2);
  background: none;
  font-family: var(--font-sans);
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
  white-space: nowrap;
  cursor: pointer;
}

.ask__more-inline:hover { background: var(--bg-4); }

@container list (width < 780px) {
  .row {
    --slot-threads: 74px;
    --slot-reviewers: 62px;
    --slot-checks: 14px;
    --slot-gap: 12px;
  }

  .row__main {
    display: contents;
  }

  .row__title {
    grid-column: 3 / -1;
  }

  .row__meta {
    grid-column: 3;
    grid-row: 2;
  }

  .row__meta__opened:not(.row__meta__opened--archived) {
    display: none;
  }

  .row__signals {
    grid-column: 4;
    grid-row: 2;
    margin-top: 2px;
    height: 18px;
  }

  .row__asks {
    margin-top: 3px;
  }
}

/* Beside an opened pull request the repository says more than who owns it. */
@container list (width < 560px) {
  .row__owner { display: none; }
}

@container list (width < 460px) {
  .row {
    --slot-threads: clamp(34px, 100cqi - 344px, 48px);
    --slot-reviewers: 40px;
    --slot-checks: 14px;
    --slot-gap: 10px;
  }

  /* The repository and the number need the room. The label's tooltip has the time too. */
  .row__standing :deep(.standing__time) { display: none; }
}

:root[data-density="compact"] .row {
  contain-intrinsic-size: auto 54px;
  padding-block: 5px 6px;
}

/* Everything in one line. The title and the repository get their room first,
 * then the author and the labels, as far as they fit in full. */
:root[data-density="compact"] .row__main {
  display: flex;
  align-items: center;
  min-width: 0;
  height: 20px;
}

:root[data-density="compact"] .row--active .row__main {
  padding-right: 88px;
}

:root[data-density="compact"] .row__title,
:root[data-density="compact"] .row__meta,
:root[data-density="compact"] .row__meta__parts {
  display: contents;
}

:root[data-density="compact"] .row__title-link {
  flex: 0 1 auto;
  font-size: var(--fs-12);
  line-height: 20px;
}

:root[data-density="compact"] .row__standing {
  flex: none;
  margin-left: 9px;
}

:root[data-density="compact"] .row__meta__part { line-height: 16px; }

:root[data-density="compact"] .row__meta__repo {
  max-width: 45%;
  margin-left: 9px;
}

/* An author without enough room wraps out of sight, like the labels do. */
:root[data-density="compact"] .row__meta__author {
  order: 1;
  display: flex;
  flex: 0 1000000 auto;
  flex-wrap: wrap;
  min-width: 0;
  height: 16px;
  overflow: hidden;
}

:root[data-density="compact"] .row__meta__author::before { content: "\200b"; }

:root[data-density="compact"] .row__author { margin-left: 7px; }

:root[data-density="compact"] .row__meta__opened { order: 1; }

:root[data-density="compact"] .row__labels { order: 2; }

:root[data-density="compact"] .row__labels__guard + .label { margin-left: 9px; }

:root[data-density="compact"] .row__meta__opened:not(.row__meta__opened--archived),
:root[data-density="compact"] .row__meta__size {
  display: none;
}

:root[data-density="compact"] .row__signals {
  height: 20px;
}

:root[data-density="compact"] .row__asks { margin-top: 0; }

@container list (width < 780px) {
  :root[data-density="compact"] .row {
    --slot-threads: 48px;
    --slot-reviewers: 44px;
    --slot-checks: 14px;
    --slot-gap: 10px;
  }

  :root[data-density="compact"] .row__main {
    display: flex;
  }

  :root[data-density="compact"] .row__title-link {
    flex: 1 1 0;
    min-width: 0;
  }

  :root[data-density="compact"] .row__standing :deep(.standing__time) {
    display: none;
  }

  :root[data-density="compact"] .row__signals {
    grid-column: 4;
    grid-row: 1;
    margin-top: 0;
    height: 20px;
  }

  :root[data-density="compact"] .row__owner,
  :root[data-density="compact"] .row__meta__author,
  :root[data-density="compact"] .row__labels { display: none; }
}

@container list (width < 620px) {
  :root[data-density="compact"] .row__meta__repo { display: none; }
}
</style>
