<script setup lang="ts">
import { computed, type Component } from "vue";
import { CircleAlert, Info, TriangleAlert } from "@lucide/vue";

type CalloutVariant = "info" | "warning" | "danger";

interface Props {
  variant?: CalloutVariant;
  /** Takes the place of the variant's own icon. */
  icon?: Component;
}

const props = withDefaults(defineProps<Props>(), {
  variant: "info",
  icon: undefined,
});

const DEFAULT_ICONS: Record<CalloutVariant, Component> = {
  info: Info,
  warning: TriangleAlert,
  danger: CircleAlert,
};

const iconComponent = computed<Component>(
  () => props.icon ?? DEFAULT_ICONS[props.variant],
);
</script>

<template>
  <div class="callout" :class="`callout--${props.variant}`">
    <span class="callout__icon" aria-hidden="true">
      <component :is="iconComponent" class="icon" />
    </span>
    <div class="callout__body">
      <slot />
    </div>
    <div v-if="$slots.actions" class="callout__actions">
      <slot name="actions" />
    </div>
  </div>
</template>

<style scoped>
.callout {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  padding: 9px 12px;
  border-radius: var(--r-3);
  font-size: var(--fs-12);
  line-height: 1.45;
  color: var(--text);
}

.callout__icon {
  display: inline-flex;
  align-items: center;
  flex: 0 0 16px;
}

.callout__body {
  flex: 1;
  min-width: 0;
  font-variant-numeric: tabular-nums;
}

.callout__actions {
  margin-left: auto;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  flex: none;
  flex-wrap: wrap;
}

.callout__body :deep(strong) {
  color: var(--text-strong);
  font-weight: 600;
}

.callout--info {
  background: var(--info-bg);
}

.callout--info .callout__icon {
  color: var(--info);
}

.callout--warning {
  background: var(--warning-bg);
}

.callout--warning .callout__icon {
  color: var(--warning);
}

.callout--danger {
  background: var(--danger-bg);
}

.callout--danger .callout__icon {
  color: var(--danger);
}
</style>
