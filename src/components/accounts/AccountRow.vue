<script setup lang="ts">
import { computed, nextTick, ref } from "vue";

import type { Account, SyncStatus } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import { SYNC_PROBLEMS } from "@/lib/syncProblems";
import { syncedAgoLabel, syncNowStatusText, syncProblemSentence } from "@/lib/syncText";
import { useAccountsStore } from "@/stores/accounts";

interface Props {
  account: Account;
  status: SyncStatus | null;
  now: number;
}

const props = defineProps<Props>();

const emit = defineEmits<{
  "sign-in": [];
  remove: [];
}>();

const accounts = useAccountsStore();
const editing = ref(false);
const draft = ref("");
const renameInput = ref<HTMLInputElement | null>(null);
const renameButton = ref<{ $el?: unknown } | null>(null);

const problem = computed(() => props.status?.problem ?? null);
const signedOut = computed(() => problem.value === "signed_out");
const problemEntry = computed(() =>
  problem.value === null ? null : SYNC_PROBLEMS[problem.value],
);

const statusText = computed<string>(() => {
  const status = props.status;
  if (status === null) return props.account.login;
  if (status.problem !== null) {
    return syncProblemSentence(status.problem, {
      logins: [props.account.login],
      lastSyncedAt: status.last_synced_at,
      resetsAt: status.budget?.resets_at ?? null,
    });
  }
  if (status.phase === "syncing") {
    return `${props.account.login} \u00b7 ${syncNowStatusText(status, props.account.login, props.now)}`;
  }
  if (status.last_synced_at === null) return props.account.login;
  return `${props.account.login} \u00b7 ${syncedAgoLabel(status.last_synced_at, props.now)}`;
});

function startRename(): void {
  draft.value = props.account.label;
  editing.value = true;
  void nextTick(() => {
    renameInput.value?.focus();
    renameInput.value?.select();
  });
}

function focusRenameButton(): void {
  void nextTick(() => {
    const element = renameButton.value?.$el;
    if (element instanceof HTMLElement) element.focus();
  });
}

async function commitRename(): Promise<void> {
  if (!editing.value) return;
  editing.value = false;
  focusRenameButton();
  const value = draft.value;
  if (value.trim() === props.account.label) return;
  await accounts.renameAccount(props.account.id, value);
}

function cancelRename(): void {
  editing.value = false;
  draft.value = props.account.label;
  focusRenameButton();
}
</script>

<template>
  <div class="account">
    <span class="account__avatar">
      <PRismAvatar
        :login="account.login"
        :avatar-url="account.avatar_url"
        tooltip=""
      />
    </span>
    <div class="account__main">
      <input
        v-if="editing"
        ref="renameInput"
        v-model="draft"
        class="input account__rename"
        :aria-label="`Account name for ${account.login}`"
        spellcheck="false"
        @keydown.enter.prevent="commitRename"
        @keydown.esc.prevent="cancelRename"
        @blur="commitRename"
      />
      <div v-else class="account__name">{{ account.label }}</div>
      <div
        class="account__line"
        :class="problemEntry === null ? undefined : `account__line--${problemEntry.tone}`"
      >
        <component
          :is="problemEntry.icon"
          v-if="problemEntry !== null"
          class="icon icon--xs"
          aria-hidden="true"
        />
        <span>{{ statusText }}</span>
      </div>
    </div>
    <div class="account__actions">
      <PRismButton
        v-if="!editing"
        ref="renameButton"
        variant="ghost"
        size="sm"
        @click="startRename"
      >
        Rename
      </PRismButton>
      <PRismButton
        :variant="signedOut ? 'default' : 'ghost'"
        size="sm"
        @click="emit('sign-in')"
      >
        Sign in again
      </PRismButton>
      <PRismButton variant="ghost" size="sm" @click="emit('remove')">
        Remove
      </PRismButton>
    </div>
  </div>
</template>

<style scoped>
.account {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 14px;
}

.account + .account {
  border-top: 1px solid var(--border-1);
}

.account__avatar {
  display: inline-flex;
  flex: none;
}

.account__avatar :deep(.avatar) {
  width: 40px;
  height: 40px;
  font-size: var(--fs-13);
}

.account__main {
  flex: 1 1 auto;
  min-width: 0;
}

.account__name {
  font-size: var(--fs-13);
  font-weight: 600;
  color: var(--text-strong);
}

.account__rename {
  height: 26px;
  max-width: 220px;
}

.account__line {
  font-size: var(--fs-11);
  color: var(--text-faint);
  display: flex;
  align-items: center;
  gap: 6px;
}

.account__line--warning {
  color: var(--warning);
}

.account__line--danger {
  color: var(--danger);
}

.account__actions {
  display: inline-flex;
  gap: 2px;
  flex: none;
}
</style>
