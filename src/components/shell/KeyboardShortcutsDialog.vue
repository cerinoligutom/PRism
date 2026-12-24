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
import { usePlatformModifier } from "@/composables/usePlatformModifier";

const open = defineModel<boolean>("open", { required: true });

useEventListener(window, "keydown", (event: KeyboardEvent) => {
  if (!open.value || event.key !== "Escape") return;
  event.preventDefault();
  open.value = false;
});

const modifier = usePlatformModifier();

const shortcuts: readonly { readonly keys: readonly string[]; readonly label: string }[] = [
  { keys: ["j", "\u2193"], label: "Next pull request" },
  { keys: ["k", "\u2191"], label: "Previous pull request" },
  { keys: ["Enter"], label: "Open the pane" },
  { keys: ["o"], label: "Open on GitHub" },
  { keys: ["u"], label: "Open on Unravel" },
  { keys: ["d"], label: "Mark the first conversation as done" },
  { keys: ["e"], label: "Archive or take out of the archive" },
  { keys: ["/", `${modifier} K`], label: "Search or filter" },
  { keys: ["Esc"], label: "Leave the search field or close the pane" },
  { keys: [`${modifier} R`, "F5"], label: "Sync now" },
  { keys: ["?"], label: "Show this dialog" },
];
</script>

<template>
  <DialogRoot v-model:open="open">
    <DialogPortal>
      <DialogOverlay class="shortcuts-dialog__overlay" />
      <DialogContent class="shortcuts-dialog">
        <header class="shortcuts-dialog__header">
          <DialogTitle class="shortcuts-dialog__title">Keyboard shortcuts</DialogTitle>
          <DialogDescription class="shortcuts-dialog__desc">
            Move around the list and act on pull requests without leaving the keyboard.
          </DialogDescription>
        </header>
        <div class="shortcuts-dialog__body">
          <dl class="shortcuts-dialog__list">
            <div
              v-for="shortcut in shortcuts"
              :key="shortcut.label"
              class="shortcuts-dialog__row"
            >
              <dt class="shortcuts-dialog__keys">
                <kbd v-for="key in shortcut.keys" :key="key">{{ key }}</kbd>
              </dt>
              <dd class="shortcuts-dialog__label">{{ shortcut.label }}</dd>
            </div>
          </dl>
          <footer class="shortcuts-dialog__foot">
            <PRismButton @click="open = false">Close</PRismButton>
          </footer>
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>

<style scoped>
.shortcuts-dialog__overlay {
  position: fixed;
  inset: 0;
  background: rgb(0 0 0 / 0.5);
  z-index: 80;
  animation: shortcuts-fade-in 0.14s ease-out;
}

.shortcuts-dialog__overlay[data-state="closed"] {
  animation: shortcuts-fade-out 0.14s ease-in;
}

.shortcuts-dialog {
  position: fixed;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  width: min(480px, calc(100vw - 32px));
  max-height: min(80vh, 640px);
  overflow: auto;
  background: var(--bg-1);
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  box-shadow: var(--shadow-3);
  z-index: 90;
  display: flex;
  flex-direction: column;
  animation: shortcuts-pop-in 0.16s ease-out;
}

.shortcuts-dialog[data-state="closed"] {
  animation: shortcuts-pop-out 0.12s ease-in;
}

.shortcuts-dialog__header {
  padding: var(--s-5) var(--s-5) var(--s-3);
  border-bottom: 1px solid var(--border-1);
}

.shortcuts-dialog__title {
  margin: 0;
  font-size: var(--fs-14);
  font-weight: 600;
  color: var(--text-strong);
  letter-spacing: -0.2px;
}

.shortcuts-dialog__desc {
  margin: 6px 0 0;
  font-size: var(--fs-12);
  color: var(--text-mute);
  line-height: var(--lh-body);
}

.shortcuts-dialog__body {
  padding: var(--s-4) var(--s-5) var(--s-5);
  display: flex;
  flex-direction: column;
  gap: var(--s-4);
}

.shortcuts-dialog__list {
  margin: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.shortcuts-dialog__row {
  display: grid;
  grid-template-columns: 124px minmax(0, 1fr);
  align-items: baseline;
  gap: 12px;
}

.shortcuts-dialog__keys {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.shortcuts-dialog__label {
  margin: 0;
  font-size: var(--fs-12);
  color: var(--text);
}

.shortcuts-dialog__foot {
  display: flex;
  justify-content: flex-end;
}

@keyframes shortcuts-fade-in {
  from {
    opacity: 0;
  }
  to {
    opacity: 1;
  }
}

@keyframes shortcuts-fade-out {
  from {
    opacity: 1;
  }
  to {
    opacity: 0;
  }
}

@keyframes shortcuts-pop-in {
  from {
    opacity: 0;
    transform: translate(-50%, calc(-50% + 6px));
  }
  to {
    opacity: 1;
    transform: translate(-50%, -50%);
  }
}

@keyframes shortcuts-pop-out {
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
  .shortcuts-dialog__overlay,
  .shortcuts-dialog,
  .shortcuts-dialog__overlay[data-state="closed"],
  .shortcuts-dialog[data-state="closed"] {
    animation: none;
  }
}
</style>
