<script setup lang="ts">
import { computed, ref, watch } from "vue";

import type { Account } from "@/api/types";
import PRismConfirmDialog from "@/components/ui/PRismConfirmDialog.vue";
import { accountErrorInfo } from "@/lib/accountErrors";
import { detectOs, keychainName } from "@/lib/platform";
import { useAccountsStore } from "@/stores/accounts";

interface Props {
  account: Account | null;
}

const props = defineProps<Props>();

const open = defineModel<boolean>("open", { required: true });

const emit = defineEmits<{ removed: [accountId: number] }>();

const accounts = useAccountsStore();
const keychain = keychainName(detectOs());
const errorMessage = ref<string | null>(null);
const busy = ref(false);

const title = computed(() => {
  const account = props.account;
  if (account === null) return "Remove account?";
  return `Remove ${account.label || account.login}?`;
});

watch(open, (isOpen) => {
  if (isOpen) errorMessage.value = null;
});

async function confirm(): Promise<void> {
  const account = props.account;
  if (account === null || busy.value) return;
  busy.value = true;
  const result = await accounts.removeAccount(account.id);
  busy.value = false;
  if (result.ok) {
    open.value = false;
    emit("removed", account.id);
    return;
  }
  const info = accountErrorInfo(result.error);
  errorMessage.value =
    info?.message ?? "Something went wrong. Try again.";
}
</script>

<template>
  <PRismConfirmDialog
    v-model:open="open"
    :title="title"
    confirm-label="Remove"
    variant="danger"
    @confirm="confirm"
  >
    <template #description>
      <span v-if="account">
        PRism forgets {{ account.login }}'s pull requests, what you've seen, done and
        archived, and the sign-in in {{ keychain }}. Nothing changes on GitHub.
      </span>
    </template>
    <p v-if="errorMessage !== null" class="remove-account__error" role="alert">
      {{ errorMessage }}
    </p>
  </PRismConfirmDialog>
</template>

<style scoped>
.remove-account__error {
  margin: 12px 0 0;
  padding: 9px 12px;
  border-radius: var(--r-3);
  background: var(--danger-bg);
  color: var(--danger);
  font-size: var(--fs-12);
  line-height: 1.45;
}
</style>
