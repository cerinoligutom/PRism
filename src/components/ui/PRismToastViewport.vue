<script setup lang="ts">
import { ref, watch } from "vue";
import { useIntervalFn } from "@vueuse/core";
import { X } from "@lucide/vue";
import { useToastStore, type ToastVariant } from "@/stores/toast";

const TICK_MS = 250;

const store = useToastStore();
const viewportEl = ref<HTMLElement | null>(null);

// Asks on each tick where the pointer and the focus are. A toast that goes away
// under the pointer sends no event for leaving it, so listening can get stuck.
const { pause, resume } = useIntervalFn(
  () => {
    const viewport = viewportEl.value;
    if (viewport === null) return;
    if (viewport.matches(":hover") || viewport.contains(document.activeElement)) return;
    store.countDown(TICK_MS);
  },
  TICK_MS,
  { immediate: false },
);

watch(
  () => store.toasts.length > 0,
  (hasToasts) => {
    if (hasToasts) resume();
    else pause();
  },
  { immediate: true },
);

function variantClass(variant: ToastVariant): string {
  return `toast-item--${variant}`;
}
</script>

<template>
  <Teleport to="body">
    <div ref="viewportEl" class="toast-viewport" role="region" aria-label="Notifications">
      <TransitionGroup
        name="toast"
        tag="div"
        class="toast-stack"
        role="status"
        aria-live="polite"
        aria-atomic="false"
      >
        <div
          v-for="toast in store.toasts"
          :key="toast.id"
          class="toast-item"
          :class="variantClass(toast.variant)"
        >
          <span class="toast-item__text">{{ toast.message }}</span>
          <button
            v-if="toast.action"
            type="button"
            class="toast-item__action"
            @click="store.runAction(toast.id)"
          >
            {{ toast.action.label }}
          </button>
          <button
            type="button"
            class="toast-item__close"
            :aria-label="`Dismiss notification: ${toast.message}`"
            @click="store.dismiss(toast.id)"
          >
            <X class="toast-item__close-icon" aria-hidden="true" />
          </button>
        </div>
      </TransitionGroup>
    </div>
  </Teleport>
</template>

<style>
.toast-viewport {
  position: fixed;
  bottom: 44px;
  right: 20px;
  z-index: 100;
  pointer-events: none;
  width: max-content;
  max-width: calc(100vw - 40px);
}

.toast-stack {
  display: flex;
  flex-direction: column;
  gap: 8px;
  align-items: flex-end;
}

.toast-item {
  pointer-events: auto;
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 10px 10px 10px 16px;
  border-radius: var(--r-3);
  font-size: var(--fs-12);
  font-weight: 500;
  background: linear-gradient(var(--toast-tint), var(--toast-tint)), var(--bg-4);
  color: var(--text-strong);
  border: 1px solid color-mix(in oklab, var(--toast-tone) 40%, var(--border-2));
  box-shadow: 0 8px 24px oklch(0 0 0 / 0.22);
  max-width: 480px;
  font-family: inherit;
  transition: transform 0.12s, box-shadow 0.12s;
}

.toast-item__text {
  white-space: pre-line;
  line-height: 1.4;
}

.toast-item__action {
  border: 0;
  border-radius: var(--r-2);
  padding: 4px 9px;
  background: color-mix(in oklab, currentColor 16%, transparent);
  color: inherit;
  font: inherit;
  font-weight: 600;
  cursor: pointer;
}

.toast-item__action:hover {
  background: color-mix(in oklab, currentColor 26%, transparent);
}

.toast-item__close {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  padding: 0;
  border: 0;
  border-radius: var(--r-2);
  background: transparent;
  color: inherit;
  cursor: pointer;
  opacity: 0.75;
}

.toast-item__close:hover {
  opacity: 1;
  background: color-mix(in oklab, currentColor 14%, transparent);
}

.toast-item__close-icon {
  width: 14px;
  height: 14px;
}

.toast-item--success {
  --toast-tone: var(--success);
  --toast-tint: var(--success-bg);
}

.toast-item--info {
  --toast-tone: var(--info);
  --toast-tint: var(--info-bg);
}

.toast-item--warning {
  --toast-tone: var(--warning);
  --toast-tint: var(--warning-bg);
}

.toast-item--danger {
  --toast-tone: var(--danger);
  --toast-tint: var(--danger-bg);
}

.toast-enter-active,
.toast-leave-active {
  transition: opacity 0.18s, transform 0.18s;
}

.toast-enter-from {
  opacity: 0;
  transform: translateX(12px);
}

.toast-leave-to {
  opacity: 0;
  transform: scale(0.96);
}

.toast-move {
  transition: transform 0.2s;
}

@media (prefers-reduced-motion: reduce) {
  .toast-enter-active,
  .toast-leave-active,
  .toast-move {
    transition: none;
  }
}
</style>
