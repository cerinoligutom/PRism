<script setup lang="ts">
import type { AskKind } from "@/api/types";
import AskMark from "@/components/ui/AskMark.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { ASK_TONE } from "@/lib/asks";
import { askTip } from "@/lib/tips";

const props = withDefaults(
  defineProps<{
    /** What it asks of you. Not set for a thread that asks nothing. */
    kind?: AskKind;
    look?: "new" | "seen";
    layout?: "thread" | "notice";
    edge?: boolean;
    head?: boolean;
    title?: string;
    path?: boolean;
  }>(),
  {
    kind: undefined,
    look: "seen",
    layout: "thread",
    edge: true,
    head: true,
    title: undefined,
    path: false,
  },
);
</script>

<template>
  <article
    class="ask-card"
    :class="[
      `ask-card--${props.layout}`,
      props.kind === undefined ? null : `tone--${ASK_TONE[props.kind]}`,
      { 'ask-card--flat': !props.edge },
    ]"
  >
    <div v-if="props.head" class="ask-card__head">
      <PRismTooltip
        v-if="props.kind !== undefined"
        v-bind="askTip(props.kind, props.look)"
        side="left"
        :as-child="true"
      >
        <AskMark :kind="props.kind" :look="props.look" :size="22" />
      </PRismTooltip>
      <span
        v-if="props.title !== undefined"
        class="ask-card__title"
        :class="{ 'ask-card__title--path': props.path }"
      >
        <bdi v-if="props.path">{{ props.title }}</bdi>
        <template v-else>{{ props.title }}</template>
      </span>
      <slot v-else name="title" />
      <div class="ask-card__side"><slot name="side" /></div>
    </div>
    <slot />
  </article>
</template>

<style scoped>
.ask-card {
  position: relative;
  border: 1px solid var(--border-2);
  border-radius: var(--r-3);
  overflow: hidden;
  background: var(--bg-2);
}

.ask-card::before {
  content: "";
  position: absolute;
  inset: 0 auto 0 0;
  width: 3px;
  background: var(--tone);
  z-index: 1;
}

.ask-card--flat {
  border: 0;
  border-radius: 0;
  background: none;
}

.ask-card--flat::before {
  display: none;
}

.ask-card__head {
  display: flex;
  align-items: center;
  gap: 9px;
  height: 36px;
  padding: 0 12px;
  border-bottom: 1px solid var(--border-1);
  min-width: 0;
  font-size: var(--fs-11);
  color: var(--text-mute);
}

.ask-card__title {
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: var(--fs-11);
  color: var(--text);
}

.ask-card__title--path {
  font-family: var(--font-mono);
  direction: rtl;
  text-align: left;
}

.ask-card__title--path bdi {
  direction: ltr;
  unicode-bidi: isolate;
}

.ask-card__side {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  margin-left: auto;
  flex: none;
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  color: var(--tone-text);
}

.ask-card--notice {
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr) auto;
  align-items: center;
  gap: 4px 9px;
  padding: 10px 12px;
  font-size: var(--fs-12);
  color: var(--text);
}

.ask-card--notice .ask-card__head {
  display: contents;
}

.ask-card--notice .ask-card__side {
  margin-left: 0;
  font-size: var(--fs-12);
  font-weight: 500;
  color: inherit;
}
</style>
