<script setup lang="ts">
import { computed } from "vue";

import PRismConfirmDialog from "@/components/ui/PRismConfirmDialog.vue";
import { type Account } from "@/stores/accounts";

interface Props {
  /** When non-null, the dialog opens targeting this account. */
  account: Account | null;
}

const props = defineProps<Props>();

const emit = defineEmits<{
  close: [];
  /** Fired when the user confirms removal. Host owns the store call so it
   * can keep its own per-account markers (e.g. expiredAccountIds) in sync. */
  confirm: [];
}>();

// The host clears `account` to close the dialog, so closing it any other way
// goes through the host as well.
const open = computed<boolean>({
  get: () => props.account !== null,
  set: (next) => {
    if (!next) emit("close");
  },
});
</script>

<template>
  <PRismConfirmDialog
    v-model:open="open"
    title="Remove account"
    confirm-label="Remove"
    variant="danger"
    @confirm="emit('confirm')"
  >
    <template #description>
      <span v-if="account">
        You're about to remove
        <code class="remove-account__name">{{ account.label || account.login }}</code> on
        <code class="remove-account__name">{{ account.host }}</code>.
      </span>
    </template>

    <p class="remove-account__warning">
      This will delete the saved sign-in from the OS keychain and clear
      the unread / archive state stored locally for this account.
      Re-adding the same identity later starts from a clean slate.
      PRism's access on GitHub stays in place until you revoke it there.
    </p>
  </PRismConfirmDialog>
</template>

<style scoped>
.remove-account__name {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text);
  background: var(--bg-3);
  padding: 1px 5px;
  border-radius: var(--r-1);
}

.remove-account__warning {
  margin: 0;
  font-size: var(--fs-12);
  color: var(--text);
  line-height: var(--lh-body);
}
</style>
