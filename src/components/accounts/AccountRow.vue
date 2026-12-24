<script setup lang="ts">
import { computed } from "vue";

import type { Account, SyncStatus } from "@/api/types";
import AccountLine from "@/components/accounts/AccountLine.vue";
import PRismButton from "@/components/ui/PRismButton.vue";

interface Props {
  account: Account;
  status: SyncStatus | null;
  now: number;
}

const props = defineProps<Props>();

const emit = defineEmits<{
  rename: [];
  "sign-in": [];
  remove: [];
}>();

const signedOut = computed<boolean>(() => props.status?.problem === "signed_out");
</script>

<template>
  <AccountLine :account="account" :status="status" :now="now">
    <template #end>
      <PRismButton variant="ghost" size="sm" @click="emit('rename')">Rename</PRismButton>
      <PRismButton
        :variant="signedOut ? 'default' : 'ghost'"
        size="sm"
        @click="emit('sign-in')"
      >
        Sign in again
      </PRismButton>
      <PRismButton variant="ghost" size="sm" @click="emit('remove')">Remove</PRismButton>
    </template>
  </AccountLine>
</template>
