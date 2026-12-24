<script setup lang="ts">
import type { Account } from "@/api/types";
import SignInFlow from "@/components/accounts/SignInFlow.vue";
import PRismDialog from "@/components/ui/PRismDialog.vue";

interface Props {
  account: Account | null;
}

defineProps<Props>();

const open = defineModel<boolean>("open", { required: true });

const emit = defineEmits<{ connected: [account: Account] }>();

function onSignedIn(account: Account): void {
  open.value = false;
  emit("connected", account);
}
</script>

<template>
  <PRismDialog v-model:open="open" title="Enter this code on GitHub">
    <SignInFlow
      v-if="open && account !== null"
      :target="{ kind: 'existing', account_id: account.id }"
      layout="dialog"
      auto-start
      @signed-in="onSignedIn"
    />
  </PRismDialog>
</template>
