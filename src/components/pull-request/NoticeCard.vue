<script setup lang="ts">
import { computed } from "vue";
import { ExternalLink } from "@lucide/vue";

import type { Ask, Row, StreamEntry } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import { askLine, type AskSegment } from "@/lib/asks";
import { askAction, requestedChangesText } from "@/lib/pullRequestAsks";
import AskIcon from "./AskIcon.vue";
import ExpandableHtml from "./ExpandableHtml.vue";
import { openExternal } from "./openExternal";

const props = defineProps<{
  ask: Ask;
  row: Row;
  stream: readonly StreamEntry[];
  now: number;
}>();

const emit = defineEmits<{ jump: [section: "checks"] }>();

const line = computed(() => askLine(props.ask, { baseBranch: props.row.base_branch, now: props.now }));
const action = computed(() => askAction(props.ask));
const firstQuote = computed<number>(() => line.value.segments.findIndex((s) => s.kind === "quote"));
const inlineSegments = computed<readonly AskSegment[]>(() =>
  firstQuote.value < 0 ? line.value.segments : line.value.segments.slice(0, firstQuote.value),
);
const detailSegments = computed<readonly AskSegment[]>(() =>
  line.value.segments.filter((segment) => segment.kind === "quote"),
);
const detailText = computed<string>(() =>
  detailSegments.value.map((segment) => segment.text).join(" "),
);
const changesComment = computed(() => requestedChangesText(props.stream, props.ask));
const timeLabel = computed<string>(() =>
  line.value.time === "now" ? "now" : `${line.value.time} ago`,
);

function runAction(): void {
  if (action.value.kind === "checks") emit("jump", "checks");
  else openExternal(props.ask.url);
}
</script>

<template>
  <article
    class="notice"
    :class="{ 'notice--danger': line.tone === 'danger' }"
    :aria-label="line.label"
  >
    <AskIcon :name="line.icon" class="notice__icon" />
    <span class="notice__line">
      <template v-for="(segment, index) in inlineSegments" :key="index">
        <template v-if="index > 0">{{ " " }}</template>
        <b v-if="segment.kind === 'strong'">{{ segment.text }}</b>
        <code v-else-if="segment.kind === 'code'">{{ segment.text }}</code>
        <template v-else>{{ segment.text }}</template>
      </template>
      <span class="notice__time">{{ " " + timeLabel }}</span>
    </span>
    <PRismButton size="sm" @click="runAction">
      {{ action.label }}
      <ExternalLink v-if="action.kind === 'github'" class="icon icon--xs" aria-hidden="true" />
    </PRismButton>
    <div v-if="changesComment !== null" class="notice__detail">
      <ExpandableHtml
        :html="changesComment.html"
        :url="changesComment.url"
        clamp
      />
    </div>
    <div v-else-if="detailText !== ''" class="notice__detail">{{ detailText }}</div>
  </article>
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

.icon--xs {
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}

.notice {
  display: grid;
  grid-template-columns: 16px minmax(0, 1fr) auto;
  align-items: center;
  gap: 4px 10px;
  padding: 10px 10px 10px 12px;
  border: 1px solid color-mix(in oklab, var(--accent) 55%, var(--border-2));
  border-radius: var(--r-3);
  background: var(--bg-2);
  font-size: var(--fs-12);
  color: var(--text);
}

.notice--danger {
  border-color: color-mix(in oklab, var(--danger) 50%, var(--border-2));
}

.notice__icon {
  color: var(--text-faint);
}

.notice--danger .notice__icon {
  color: var(--danger);
}

.notice__line {
  min-width: 0;
}

.notice__line b {
  color: var(--text-strong);
  font-weight: 600;
}

.notice__line code {
  font: var(--fs-11) var(--font-mono);
  color: var(--text-mute);
}

.notice__time {
  color: var(--text-mute);
}

.notice__detail {
  grid-column: 2 / -1;
  min-width: 0;
  font-size: var(--fs-12);
  color: var(--text-mute);
}
</style>
