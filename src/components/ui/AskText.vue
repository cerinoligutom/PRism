<script setup lang="ts">
import type { AskSegment } from "@/lib/asks";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";

const props = withDefaults(
  defineProps<{
    segments: readonly AskSegment[];
    /** Tooltips for code paths mount only when the row is hovered or focused. */
    active?: boolean;
    /** Dim the whole line, for asks that no longer need you. */
    muted?: boolean;
  }>(),
  { active: false, muted: false },
);
</script>

<template>
  <span class="ask-text" :class="{ 'ask-text--muted': props.muted }">
    <template v-for="(segment, index) in props.segments" :key="index">
      <template v-if="index > 0">{{ " " }}</template>
      <b v-if="segment.kind === 'strong'">{{ segment.text }}</b>
      <PRismTooltip
        v-else-if="segment.kind === 'code' && segment.title !== undefined"
        :text="segment.title"
        :disabled="!props.active"
        :as-child="true"
      >
        <code class="ask-text__code">{{ segment.text }}</code>
      </PRismTooltip>
      <code v-else-if="segment.kind === 'code'" class="ask-text__code">{{ segment.text }}</code>
      <q v-else-if="segment.kind === 'quote'" class="ask-text__quote">{{ segment.text }}</q>
      <template v-else>{{ segment.text }}</template>
    </template>
  </span>
</template>

<style scoped>
.ask-text {
  font-variant-numeric: tabular-nums;
}

.ask-text b {
  font-weight: 600;
  color: var(--text-strong);
}

.ask-text__code {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text-mute);
}

.ask-text__quote {
  color: var(--text);
  quotes: none;
  margin-left: 0.3em;
}

.ask-text--muted b,
.ask-text--muted .ask-text__code,
.ask-text--muted .ask-text__quote {
  color: var(--text-faint);
}

.ask-text--muted b {
  font-weight: 500;
}
</style>
