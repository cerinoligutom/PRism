<script setup lang="ts">
import { X } from "@lucide/vue";
import {
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
} from "reka-ui";

import PRismIconButton from "@/components/ui/PRismIconButton.vue";
import { moveFocus } from "@/lib/focus";

interface Props {
  title: string;
}

defineProps<Props>();

const open = defineModel<boolean>("open", { required: true });

/** A dialog starts in its first field, otherwise on the first button of its footer. */
function onOpenAutoFocus(event: Event): void {
  if (!(event.target instanceof HTMLElement)) return;
  const field = event.target.querySelector<
    HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement
  >("input, select, textarea");
  if (field !== null) {
    event.preventDefault();
    field.focus();
    if (!(field instanceof HTMLSelectElement)) field.select();
    return;
  }
  const action = event.target.querySelector<HTMLButtonElement>(".dialog__foot button");
  if (action === null) return;
  event.preventDefault();
  moveFocus(action);
}
</script>

<template>
  <DialogRoot v-model:open="open">
    <DialogPortal>
      <DialogOverlay class="scrim" />
      <DialogContent
        class="dialog"
        v-bind="$slots.description ? {} : { 'aria-describedby': undefined }"
        @open-auto-focus="onOpenAutoFocus"
        @keydown.escape="open = false"
      >
        <header class="dialog__head">
          <DialogTitle class="dialog__title">{{ title }}</DialogTitle>
          <DialogClose as-child>
            <PRismIconButton label="Close">
              <X class="icon" aria-hidden="true" />
            </PRismIconButton>
          </DialogClose>
        </header>
        <div class="dialog__body">
          <DialogDescription v-if="$slots.description" class="dialog__desc">
            <slot name="description" />
          </DialogDescription>
          <slot />
        </div>
        <footer v-if="$slots.footer" class="dialog__foot">
          <slot name="footer" />
        </footer>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>

<style scoped>
.scrim {
  position: fixed;
  inset: 0;
  background: var(--bg-overlay);
  z-index: 20;
  animation: dialog-fade-in 0.14s ease-out;
}

.scrim[data-state="closed"] {
  animation: dialog-fade-out 0.12s ease-in;
}

.dialog {
  position: fixed;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  width: min(440px, calc(100vw - 32px));
  max-height: calc(100vh - 48px);
  z-index: 30;
  display: flex;
  flex-direction: column;
  background: var(--bg-2);
  border: 1px solid var(--border-2);
  border-radius: var(--r-4);
  box-shadow: var(--shadow-3);
  animation: dialog-pop-in 0.16s ease-out;
}

.dialog[data-state="closed"] {
  animation: dialog-pop-out 0.12s ease-in;
}

.dialog__head {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 16px 12px 0 20px;
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
  flex: none;
}

.dialog__title {
  margin: 0;
  font-size: inherit;
  font-weight: inherit;
  color: inherit;
  letter-spacing: 0;
  flex: 1 1 auto;
  min-width: 0;
}

.dialog__body {
  padding: 8px 20px 20px;
  font-size: var(--fs-12);
  line-height: 1.55;
  color: var(--text-mute);
  overflow: auto;
  min-height: 0;
}

.dialog__desc {
  margin: 0;
}

.dialog__desc:not(:last-child) {
  margin-bottom: 12px;
}

.dialog__foot {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  padding: 0 20px 18px;
  flex: none;
}

@keyframes dialog-fade-in {
  from { opacity: 0; }
  to { opacity: 1; }
}

@keyframes dialog-fade-out {
  from { opacity: 1; }
  to { opacity: 0; }
}

@keyframes dialog-pop-in {
  from {
    opacity: 0;
    transform: translate(-50%, calc(-50% + 6px));
  }
  to {
    opacity: 1;
    transform: translate(-50%, -50%);
  }
}

@keyframes dialog-pop-out {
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
  .scrim,
  .dialog,
  .scrim[data-state="closed"],
  .dialog[data-state="closed"] {
    animation: none;
  }
}
</style>
