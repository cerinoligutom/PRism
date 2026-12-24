<script setup lang="ts">
import { nextTick, ref, watch } from "vue";
import { useIntervalFn } from "@vueuse/core";
import { X } from "@lucide/vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import { moveFocus } from "@/lib/focus";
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

/**
 * What had the focus before a button in a toast got it with the keyboard. The
 * toast takes its buttons with it. The pointer leaves the focus where it is.
 */
let cameFrom: HTMLElement | null = null;

function onFocusIn(event: FocusEvent): void {
  const from = event.relatedTarget;
  if (from instanceof Node && viewportEl.value?.contains(from) === true) return;
  cameFrom = from instanceof HTMLElement ? from : null;
}

async function leave(act: () => void): Promise<void> {
  const hadFocus = viewportEl.value?.contains(document.activeElement) === true;
  act();
  if (!hadFocus) return;
  await nextTick();
  if (cameFrom?.isConnected === true) moveFocus(cameFrom, { preventScroll: true });
}

function variantClass(variant: ToastVariant): string {
  return `toast-item--${variant}`;
}
</script>

<template>
  <Teleport to="body">
    <div ref="viewportEl" class="toast-viewport" role="region" aria-label="Notifications" @focusin="onFocusIn">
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
          <PRismButton
            v-if="toast.action"
            class="toast-item__action"
            size="sm"
            @mousedown.prevent
            @click="leave(() => store.runAction(toast.id))"
          >
            {{ toast.action.label }}
          </PRismButton>
          <PRismButton
            class="toast-item__close"
            variant="ghost"
            quiet
            icon
            size="sm"
            :aria-label="`Dismiss notification: ${toast.message}`"
            @mousedown.prevent
            @click="leave(() => store.dismiss(toast.id))"
          >
            <X class="icon icon--sm" aria-hidden="true" />
          </PRismButton>
        </div>
      </TransitionGroup>
    </div>
  </Teleport>
</template>

<style>
.toast-viewport {
  position: fixed;
  bottom: 20px;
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
