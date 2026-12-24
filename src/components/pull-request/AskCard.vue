<script setup lang="ts">
import AskMark from "@/components/ui/AskMark.vue";
import type { AskIcon } from "@/lib/asks";

const props = withDefaults(
  defineProps<{
    icon?: AskIcon;
    look?: "new" | "seen";
    layout?: "thread" | "notice";
    edge?: boolean;
    head?: boolean;
  }>(),
  {
    icon: undefined,
    look: "seen",
    layout: "thread",
    edge: true,
    head: true,
  },
);
</script>

<template>
  <article
    class="ask-card"
    :class="[`ask-card--${props.layout}`, { 'ask-card--flat': !props.edge }]"
  >
    <div v-if="props.head" class="ask-card__head">
      <AskMark v-if="props.icon !== undefined" :icon="props.icon" :look="props.look" :size="22" />
      <slot name="title" />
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
  background: var(--accent);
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

.ask-card__side {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  margin-left: auto;
  flex: none;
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
}

.ask-card__head :deep(.thread__path) {
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font: var(--fs-11) var(--font-mono);
  color: var(--text);
  direction: rtl;
  text-align: left;
}

.ask-card__head :deep(.thread__path bdi) {
  direction: ltr;
  unicode-bidi: isolate;
}

.ask-card__head :deep(.thread__path--plain) {
  font-family: inherit;
  direction: ltr;
}

.ask-card__head :deep(.thread__state) {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  flex: none;
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
}

.ask-card__head :deep(.thread__state--ask) {
  color: var(--accent-strong);
  font-weight: 600;
}
</style>
