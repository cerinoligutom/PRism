<script setup lang="ts">
import { useEventListener } from "@vueuse/core";
import {
  DialogContent,
  DialogDescription,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
} from "reka-ui";

import PRismButton from "@/components/ui/PRismButton.vue";

interface Props {
  title: string;
  /** What the button that goes ahead says. */
  confirmLabel: string;
  variant?: "primary" | "danger";
}

withDefaults(defineProps<Props>(), { variant: "primary" });

/** Esc, a click outside and Cancel close it. Confirming leaves that to the host. */
const open = defineModel<boolean>("open", { required: true });

useEventListener(window, "keydown", (event: KeyboardEvent) => {
  if (!open.value || event.key !== "Escape") return;
  event.preventDefault();
  open.value = false;
});

const emit = defineEmits<{ confirm: [] }>();
</script>

<template>
  <DialogRoot v-model:open="open">
    <DialogPortal>
      <DialogOverlay class="confirm-dialog__overlay" />
      <DialogContent class="confirm-dialog">
        <header class="confirm-dialog__header">
          <DialogTitle class="confirm-dialog__title">{{ title }}</DialogTitle>
          <DialogDescription class="confirm-dialog__desc">
            <slot name="description" />
          </DialogDescription>
        </header>

        <div class="confirm-dialog__body">
          <slot />
          <footer class="confirm-dialog__foot">
            <PRismButton @click="open = false">Cancel</PRismButton>
            <PRismButton :variant="variant" @click="emit('confirm')">
              {{ confirmLabel }}
            </PRismButton>
          </footer>
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>

<style scoped>
.confirm-dialog__overlay {
  position: fixed;
  inset: 0;
  background: rgb(0 0 0 / 0.5);
  /* As in ReauthDialog, above the drawer (60-70) and tooltips (50). */
  z-index: 80;
  animation: confirm-dialog-fade-in 0.14s ease-out;
}

.confirm-dialog__overlay[data-state="closed"] {
  animation: confirm-dialog-fade-out 0.14s ease-in;
}

.confirm-dialog {
  position: fixed;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  width: min(440px, calc(100vw - 32px));
  background: var(--bg-1);
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  box-shadow: var(--shadow-3);
  z-index: 90;
  display: flex;
  flex-direction: column;
  animation: confirm-dialog-pop-in 0.16s ease-out;
}

.confirm-dialog[data-state="closed"] {
  animation: confirm-dialog-pop-out 0.12s ease-in;
}

.confirm-dialog__header {
  padding: var(--s-5) var(--s-5) var(--s-3);
  border-bottom: 1px solid var(--border-1);
}

.confirm-dialog__title {
  margin: 0;
  font-size: var(--fs-14);
  font-weight: 600;
  color: var(--text-strong);
  letter-spacing: -0.2px;
}

.confirm-dialog__desc {
  margin: 6px 0 0;
  font-size: var(--fs-12);
  color: var(--text-mute);
  line-height: var(--lh-body);
}

.confirm-dialog__body {
  padding: var(--s-4) var(--s-5) var(--s-5);
  display: flex;
  flex-direction: column;
  gap: var(--s-4);
}

.confirm-dialog__foot {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: var(--s-2);
}

@keyframes confirm-dialog-fade-in {
  from { opacity: 0; }
  to { opacity: 1; }
}

@keyframes confirm-dialog-fade-out {
  from { opacity: 1; }
  to { opacity: 0; }
}

@keyframes confirm-dialog-pop-in {
  from {
    opacity: 0;
    transform: translate(-50%, calc(-50% + 6px));
  }
  to {
    opacity: 1;
    transform: translate(-50%, -50%);
  }
}

@keyframes confirm-dialog-pop-out {
  from {
    opacity: 1;
    transform: translate(-50%, -50%);
  }
  to {
    opacity: 0;
    transform: translate(-50%, calc(-50% + 6px));
  }
}

@media (prefers-reduced-motion: reduce) {
  .confirm-dialog__overlay,
  .confirm-dialog,
  .confirm-dialog__overlay[data-state="closed"],
  .confirm-dialog[data-state="closed"] {
    animation: none;
  }
}
</style>
