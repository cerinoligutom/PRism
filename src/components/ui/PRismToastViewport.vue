<script setup lang="ts">
import { ref, watch } from "vue";
import { X } from "@lucide/vue";
import { useToastStore, type ToastVariant } from "@/stores/toast";

const store = useToastStore();
const hovered = ref(false);
const focused = ref(false);

watch([hovered, focused], ([isHovered, isFocused]) => {
  if (isHovered || isFocused) store.pause();
  else store.resume();
});

// A toast that goes away under the pointer or with the focus in it may send no
// event for leaving it, and the others would stay forever.
watch(
  () => store.toasts.length,
  (count, before) => {
    if (count >= before) return;
    hovered.value = false;
    focused.value = false;
  },
);

function variantClass(variant: ToastVariant): string {
  return `toast-item--${variant}`;
}
</script>

<template>
  <Teleport to="body">
    <div class="toast-viewport" role="region" aria-label="Notifications">
      <TransitionGroup
        name="toast"
        tag="div"
        class="toast-stack"
        role="status"
        aria-live="polite"
        aria-atomic="false"
        @pointerover="hovered = true"
        @pointerleave="hovered = false"
        @focusin="focused = true"
        @focusout="focused = false"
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
  background: var(--bg-4);
  color: var(--text-strong);
  border: 1px solid var(--border-2);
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
  background: var(--success-bg);
  color: var(--success);
  border-color: color-mix(in oklch, var(--success) 30%, transparent);
}

.toast-item--info {
  background: var(--info-bg);
  color: var(--info);
  border-color: color-mix(in oklch, var(--info) 30%, transparent);
}

.toast-item--warning {
  background: var(--warning-bg);
  color: var(--warning);
  border-color: color-mix(in oklch, var(--warning) 30%, transparent);
}

.toast-item--danger {
  background: var(--danger-bg);
  color: var(--danger);
  border-color: color-mix(in oklch, var(--danger) 30%, transparent);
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
