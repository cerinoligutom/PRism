<script setup lang="ts">
import { computed } from "vue";
import { ExternalLink } from "@lucide/vue";

import type { Ask, Row, StreamEntry } from "@/api/types";
import AskText from "@/components/ui/AskText.vue";
import PRismAge from "@/components/ui/PRismAge.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import { useOpenLink } from "@/composables/useOpenLink";
import { askLine, type AskSegment } from "@/lib/asks";
import { askAction, requestedChangesText } from "@/lib/pullRequestAsks";
import AskCard from "./AskCard.vue";
import ExpandableHtml from "./ExpandableHtml.vue";

const props = defineProps<{
  ask: Ask;
  row: Row;
  stream: readonly StreamEntry[];
  now: number;
}>();

const emit = defineEmits<{ jump: [section: "checks"] }>();
const { openLink } = useOpenLink();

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
const timeKind = computed<"ago" | "for" | "started" | "none">(() => {
  const { kind, names } = props.ask;
  if (kind === "behind" || kind === "blocked") return "none";
  if (kind === "conflicts" || (kind === "ready" && names.length === 0)) return "for";
  if (kind === "unsubmitted_review") return "started";
  return "ago";
});

function runAction(): void {
  if (action.value.kind === "checks") emit("jump", "checks");
  else void openLink(props.ask.url);
}
</script>

<template>
  <AskCard
    class="notice"
    layout="notice"
    :icon="line.icon"
    :look="ask.is_new ? 'new' : 'seen'"
    :aria-label="line.label"
  >
    <template #title>
      <span class="notice__line"><AskText :segments="inlineSegments" /><template v-if="timeKind === 'ago'">{{ " " }}</template><template v-else-if="timeKind === 'for'">{{ " " }}for{{ " " }}</template><template v-else-if="timeKind === 'started'">, started{{ " " }}</template><PRismAge v-if="timeKind !== 'none'" :at="ask.at" :now="now" :ago="timeKind !== 'for'" :active="true" /></span>
    </template>
    <template #side>
      <PRismButton size="sm" @click="runAction">
        {{ action.label }}
        <ExternalLink v-if="action.kind === 'github'" class="icon icon--xs" aria-hidden="true" />
      </PRismButton>
    </template>
    <div v-if="changesComment !== null" class="notice__detail">
      <ExpandableHtml
        :html="changesComment.html"
        :url="changesComment.url"
        clamp
      />
    </div>
    <div v-else-if="detailText !== ''" class="notice__detail">{{ detailText }}</div>
  </AskCard>
</template>

<style scoped>
.notice__line {
  min-width: 0;
  font-variant-numeric: tabular-nums;
}

.notice__detail {
  grid-column: 2 / -1;
  min-width: 0;
  font-size: var(--fs-12);
  color: var(--text-mute);
}
</style>
