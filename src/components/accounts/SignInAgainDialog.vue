<script setup lang="ts">
import { computed } from "vue";

import type { Account } from "@/api/types";
import SignInFlow from "@/components/accounts/SignInFlow.vue";
import PRismDialog from "@/components/ui/PRismDialog.vue";

interface Props {
  account: Account | null;
}

const props = defineProps<Props>();

const open = defineModel<boolean>("open", { required: true });

const emit = defineEmits<{ connected: [account: Account] }>();

/** GitHub connects whoever is signed in to the browser, so it says who that should be. */
const title = computed<string>(() =>
  props.account === null ? "Sign in again" : `Sign in again as ${props.account.login}`,
);

function onSignedIn(account: Account): void {
  open.value = false;
  emit("connected", account);
}
</script>

<template>
  <PRismDialog v-model:open="open" :title="title">
    <SignInFlow
      v-if="open && account !== null"
      :target="{ kind: 'existing', account_id: account.id }"
      layout="dialog"
      auto-start
      @signed-in="onSignedIn"
    />
  </PRismDialog>
</template>
