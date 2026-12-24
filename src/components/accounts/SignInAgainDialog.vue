<script setup lang="ts">
import { computed, ref } from "vue";

import type { Account } from "@/api/types";
import SignInFlow from "@/components/accounts/SignInFlow.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismDialog from "@/components/ui/PRismDialog.vue";

interface Props {
  account: Account | null;
}

const props = defineProps<Props>();

const open = defineModel<boolean>("open", { required: true });

const emit = defineEmits<{ connected: [account: Account] }>();

const flow = ref<InstanceType<typeof SignInFlow> | null>(null);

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
      ref="flow"
      :target="{ kind: 'existing', account_id: account.id }"
      layout="dialog"
      auto-start
      @signed-in="onSignedIn"
    />
    <template #footer>
      <PRismButton @click="open = false">Cancel</PRismButton>
      <PRismButton
        v-if="flow?.canRetry"
        variant="primary"
        @click="flow?.start()"
      >
        Try again
      </PRismButton>
    </template>
  </PRismDialog>
</template>
