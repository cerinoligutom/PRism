<script setup lang="ts">
import { ref } from "vue";
import { ExternalLink, KeyRound, Plus } from "@lucide/vue";

import { backend } from "@/api";
import type { Account } from "@/api/types";
import AccountRow from "@/components/accounts/AccountRow.vue";
import AddAccountDialog from "@/components/accounts/AddAccountDialog.vue";
import RemoveAccountDialog from "@/components/accounts/RemoveAccountDialog.vue";
import SignInAgainDialog from "@/components/accounts/SignInAgainDialog.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useAccountsStore } from "@/stores/accounts";
import { useSyncStore } from "@/stores/sync";
import { useToastStore } from "@/stores/toast";
import SettingsGroup from "@/views/settings/SettingsGroup.vue";
import SettingsOption from "@/views/settings/SettingsOption.vue";
import SettingsOptions from "@/views/settings/SettingsOptions.vue";

const accounts = useAccountsStore();
const sync = useSyncStore();
const toast = useToastStore();
const now = useNowSeconds();

const addOpen = ref(false);
const signInOpen = ref(false);
const signInAccount = ref<Account | null>(null);
const removeOpen = ref(false);
const removeAccount = ref<Account | null>(null);

function statusFor(accountId: number) {
  return sync.statuses.find((status) => status.account_id === accountId) ?? null;
}

function openSignIn(account: Account): void {
  signInAccount.value = account;
  signInOpen.value = true;
}

function openRemove(account: Account): void {
  removeAccount.value = account;
  removeOpen.value = true;
}

function onConnected(account: Account): void {
  toast.show(`${account.login} is connected.`, { variant: "success" });
}

async function reviewAccess(): Promise<void> {
  try {
    const url = await backend.githubAccessUrl();
    await backend.openUrl(url);
  } catch {
    toast.show("Couldn't open GitHub.", { variant: "danger" });
  }
}
</script>

<template>
  <SettingsGroup title="Accounts">
    <template #text>
      PRism shows the pull requests of all of them together. Pick one in the sidebar to see
      only its own.
    </template>
    <template #side>
      <PRismButton size="sm" @click="addOpen = true">
        <Plus class="icon icon--xs" aria-hidden="true" />
        Add an account
      </PRismButton>
    </template>
    <SettingsOptions>
      <AccountRow
        v-for="account in accounts.accounts"
        :key="account.id"
        :account="account"
        :status="statusFor(account.id)"
        :now="now"
        @sign-in="openSignIn(account)"
        @remove="openRemove(account)"
      />
    </SettingsOptions>
  </SettingsGroup>

  <SettingsGroup title="What PRism can access">
    <template #text>
      PRism asks for <code>repo</code> and <code>read:org</code>, because GitHub has nothing
      smaller that includes private pull requests and your teams. <code>repo</code> would
      also allow changes. PRism never makes any: replying, reviewing and merging stay on
      GitHub.
    </template>
    <SettingsOptions>
      <SettingsOption
        :icon="KeyRound"
        name="Your sign-ins are in the macOS keychain"
        text="They never leave this computer, except to GitHub itself"
      />
      <SettingsOption
        :icon="ExternalLink"
        name="Organisations can hide their pull requests from PRism"
        text="Their owners approve apps on GitHub. Ask for access there if something is missing."
      >
        <template #control>
          <PRismButton size="sm" @click="reviewAccess">
            Review access on GitHub
            <ExternalLink class="icon icon--xs" aria-hidden="true" />
          </PRismButton>
        </template>
      </SettingsOption>
    </SettingsOptions>
  </SettingsGroup>

  <AddAccountDialog v-model:open="addOpen" @connected="onConnected" />
  <SignInAgainDialog
    v-model:open="signInOpen"
    :account="signInAccount"
    @connected="onConnected"
  />
  <RemoveAccountDialog
    v-model:open="removeOpen"
    :account="removeAccount"
  />
</template>

<style scoped>
.icon {
  width: 16px;
  height: 16px;
  flex: none;
  stroke: currentColor;
  fill: none;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.icon--xs {
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}
</style>
