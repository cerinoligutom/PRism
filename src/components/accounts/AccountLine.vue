<script setup lang="ts">
import { computed } from "vue";

import type { Account, SyncStatus } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import { SYNC_PROBLEMS, type SyncProblemEntry } from "@/lib/syncProblems";
import { accountStatusText } from "@/lib/syncText";

interface Props {
  account: Account;
  status: SyncStatus | null;
  now: number;
}

const props = defineProps<Props>();

const problem = computed(() => props.status?.problem ?? null);
const problemEntry = computed<SyncProblemEntry | null>(() =>
  problem.value === null ? null : SYNC_PROBLEMS[problem.value],
);

const statusText = computed<string>(() =>
  accountStatusText(props.status, props.account.login, props.now),
);
</script>

<template>
  <div class="account-line">
    <PRismAvatar
      :login="account.login"
      :avatar-url="account.avatar_url"
      size="lg"
      :tooltip="null"
    />
    <div class="account-line__main">
      <div class="account-line__name">
        {{ account.label }}
        <span v-if="account.login !== account.label" class="account-line__login">{{
          account.login
        }}</span>
      </div>
      <div
        class="account-line__line"
        :class="
          problemEntry === null ? undefined : `account-line__line--${problemEntry.tone}`
        "
      >
        <component
          :is="problemEntry.icon"
          v-if="problemEntry !== null"
          class="icon icon--xs"
          aria-hidden="true"
        />
        <span>{{ statusText }}</span>
      </div>
      <slot />
    </div>
    <div v-if="$slots.end" class="account-line__end"><slot name="end" /></div>
  </div>
</template>

<style scoped>
.account-line {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 14px;
}

.account-line + .account-line {
  border-top: 1px solid var(--border-1);
}

.account-line__main {
  flex: 1 1 auto;
  min-width: 0;
}

.account-line__name {
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
}

.account-line__login {
  margin-left: 4px;
  font-size: var(--fs-11);
  font-weight: 400;
  color: var(--text-faint);
}

.account-line__line {
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
  display: flex;
  align-items: center;
  gap: 6px;
}

.account-line__line--warning {
  color: var(--warning);
}

.account-line__line--danger {
  color: var(--danger);
}

.account-line__end {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  flex: none;
  align-self: center;
}
</style>
