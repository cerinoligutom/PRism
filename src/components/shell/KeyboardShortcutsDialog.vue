<script setup lang="ts">
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismDialog from "@/components/ui/PRismDialog.vue";
import { usePlatformModifier } from "@/composables/usePlatformModifier";

const open = defineModel<boolean>("open", { required: true });

const modifier = usePlatformModifier();

const shortcuts: readonly { readonly keys: readonly string[]; readonly label: string }[] = [
  { keys: ["j", "\u2193"], label: "Next pull request" },
  { keys: ["k", "\u2191"], label: "Previous pull request" },
  { keys: ["Enter"], label: "Open the pane" },
  { keys: ["o"], label: "Open on GitHub" },
  { keys: ["u"], label: "Open on Unravel" },
  { keys: ["Shift O"], label: "Open all in the group on GitHub" },
  { keys: ["Shift U"], label: "Open all in the group on Unravel" },
  { keys: ["d"], label: "Mark the first conversation as done" },
  { keys: ["e"], label: "Archive or take out of the archive" },
  { keys: [`${modifier} Z`], label: "Undo" },
  { keys: ["/", `${modifier} K`], label: "Search or filter" },
  { keys: [`${modifier} ,`], label: "Open settings" },
  { keys: ["Esc"], label: "Leave the search field or close the pane" },
  { keys: [`${modifier} R`, "F5"], label: "Sync now" },
  { keys: ["?"], label: "Show this dialog" },
];
</script>

<template>
  <PRismDialog v-model:open="open" title="Keyboard shortcuts">
    <template #description>
      Move around the list and act on pull requests without leaving the keyboard.
    </template>
    <dl class="shortcuts-dialog__list">
      <div v-for="shortcut in shortcuts" :key="shortcut.label" class="shortcuts-dialog__row">
        <dt class="shortcuts-dialog__keys">
          <kbd v-for="key in shortcut.keys" :key="key">{{ key }}</kbd>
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
</style>
