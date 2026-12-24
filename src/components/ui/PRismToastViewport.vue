<script setup lang="ts">
import { X } from "@lucide/vue";
import { useToastStore, type Toast, type ToastVariant } from "@/stores/toast";

const store = useToastStore();

function variantClass(variant: ToastVariant): string {
  return `toast-item--${variant}`;
}

function runAction(toast: Toast): void {
  if (toast.action === undefined) return;
  store.dismiss(toast.id);
  toast.action.run();
}
</script>

<template>
  <Teleport to="body">
    <div class="toast-viewport" role="region" aria-label="Notifications">
      <TransitionGroup name="toast" tag="div" class="toast-stack">
        <div
          v-for="toast in store.toasts"
          :key="toast.id"
          class="toast-item"
          :class="variantClass(toast.variant)"
          role="status"
        >
          <span class="toast-item__text">{{ toast.message }}</span>
          <button
            v-if="toast.action"
            type="button"
            class="toast-item__action"
            @click="runAction(toast)"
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
