<script setup lang="ts">
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismDialog from "@/components/ui/PRismDialog.vue";
import { keyLabel } from "@/lib/platform";
import { KEYBOARD_SHORTCUTS } from "@/lib/shortcuts";

const open = defineModel<boolean>("open", { required: true });
const shortcuts = KEYBOARD_SHORTCUTS;
</script>

<template>
  <PRismDialog v-model:open="open" title="Keyboard shortcuts">
    <template #description>
      Move around the list and act on pull requests without leaving the keyboard.
    </template>
    <dl class="shortcuts-dialog__list">
      <div v-for="shortcut in shortcuts" :key="shortcut.label" class="shortcuts-dialog__row">
        <dt class="shortcuts-dialog__keys">
          <kbd v-for="key in shortcut.keys" :key="key">{{ keyLabel(key) }}</kbd>
        </dt>
        <dd class="shortcuts-dialog__label">{{ shortcut.label }}</dd>
      </div>
    </dl>
    <template #footer>
      <PRismButton @click="open = false">Close</PRismButton>
    </template>
  </PRismDialog>
</template>

<style scoped>
.shortcuts-dialog__list {
  margin: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.shortcuts-dialog__row {
  display: grid;
  grid-template-columns: 124px minmax(0, 1fr);
  align-items: center;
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
</style>
