<script setup lang="ts">
import { computed } from "vue";
import {
  Archive,
  ExternalLink,
  LoaderCircle,
  RefreshCw,
} from "@lucide/vue";

import type { Account, SyncStatus } from "@/api/types";
import AccountLine from "@/components/accounts/AccountLine.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismCallout from "@/components/ui/PRismCallout.vue";
import PRismProgress from "@/components/ui/PRismProgress.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import { useOpenLink } from "@/composables/useOpenLink";
import { useNowEverySecond } from "@/composables/useNowSeconds";
import { keyLabel } from "@/lib/platform";
import { archiveDaysChoices, syncIntervalChoices } from "@/lib/settingsChoices";
import { SYNC_PROBLEMS } from "@/lib/syncProblems";
import {
  allowancePercent,
  allowanceText,
  isLowAllowance,
  unreadableSentence,
} from "@/lib/syncText";
import { useAccountsStore } from "@/stores/accounts";
import { useSettingsStore } from "@/stores/settings";
import { useSyncStore } from "@/stores/sync";
import SettingsGroup from "@/views/settings/SettingsGroup.vue";
import SettingsOption from "@/views/settings/SettingsOption.vue";
import SettingsOptions from "@/views/settings/SettingsOptions.vue";

interface SyncRow {
  readonly account: Account;
  readonly status: SyncStatus | null;
  readonly problem: SyncStatus["problem"];
  readonly budget: SyncStatus["budget"];
  readonly percent: number;
  readonly low: boolean;
  readonly allowance: string;
}

const accounts = useAccountsStore();
const settings = useSettingsStore();
const sync = useSyncStore();
const { openGitHubAccess } = useOpenLink();
const now = useNowEverySecond();

const syncSeconds = computed(() =>
  syncIntervalChoices(settings.settings.sync_seconds).map((choice) => ({
    value: String(choice.value),
    label: choice.label,
  })),
);

const archiveDays = computed(() =>
  archiveDaysChoices(settings.settings.archive_after_days).map((choice) => ({
    value: String(choice.value),
    label: choice.label,
  })),
);

const rows = computed<SyncRow[]>(() =>
  accounts.accounts.map((account) => {
    const status =
      sync.statuses.find((entry) => entry.account_id === account.id) ?? null;
    const budget = status?.budget ?? null;
    return {
      account,
      status,
      problem: status?.problem ?? null,
      budget,
      percent: budget === null ? 0 : allowancePercent(budget),
      low: budget !== null && isLowAllowance(budget),
      allowance: budget === null ? "" : allowanceText(budget),
    };
  }),
);

const syncing = computed<boolean>(() =>
  sync.statuses.some((status) => status.phase === "syncing"),
);

const unreadable = computed(() => unreadableSentence(sync.unreadable));

function setSyncSeconds(value: string): void {
  const seconds = Number(value);
  if (!Number.isFinite(seconds)) return;
  void settings.save({ sync_seconds: seconds });
}

function setArchiveDays(value: string): void {
  const days = Number(value);
  if (!Number.isFinite(days)) return;
  void settings.save({ archive_after_days: days });
}

async function reviewAccess(): Promise<void> {
  await openGitHubAccess();
}
</script>

<template>
  <SettingsGroup title="Sync">
    <SettingsOptions>
      <SettingsOption
        :icon="RefreshCw"
        name="Look for changes on GitHub"
        :text="`Also when you come back to PRism, and with ${keyLabel('Mod+R')}`"
      >
        <template #control>
          <PRismSelect
            :model-value="String(settings.settings.sync_seconds)"
            :options="syncSeconds"
            size="sm"
            aria-label="Look for changes on GitHub"
            @update:model-value="setSyncSeconds"
          />
        </template>
      </SettingsOption>
      <SettingsOption
        :icon="Archive"
        name="Archive merged and closed pull requests"
        text="Counted from their last update. You can take them out of the archive again."
      >
        <template #control>
          <PRismSelect
            :model-value="String(settings.settings.archive_after_days)"
            :options="archiveDays"
            size="sm"
            aria-label="Archive merged and closed pull requests"
            @update:model-value="setArchiveDays"
          />
        </template>
      </SettingsOption>
    </SettingsOptions>
  </SettingsGroup>

  <SettingsGroup title="Last sync">
    <template #side>
      <PRismButton
        size="sm"
        :disabled="syncing"
        :aria-busy="syncing"
        @click="sync.syncNow()"
      >
        <LoaderCircle
          v-if="syncing"
          class="icon icon--xs icon--spin"
          aria-hidden="true"
        />
        Sync now
      </PRismButton>
    </template>
    <SettingsOptions>
      <AccountLine
        v-for="row in rows"
        :key="row.account.id"
        :account="row.account"
        :status="row.status"
        :now="now"
      >
        <div v-if="row.budget !== null" class="allowance">
          <PRismProgress
            class="allowance__bar"
            :value="Math.round(row.percent)"
            :max="100"
            label="GitHub allowance"
            :tone="row.low ? 'warning' : 'ok'"
          />
          <span>{{ row.allowance }}</span>
        </div>
        <template v-if="row.problem === 'signed_out'" #end>
          <PRismButton size="sm" to="/settings/accounts">Sign in again</PRismButton>
        </template>
      </AccountLine>
    </SettingsOptions>
    <PRismCallout
      v-if="sync.unreadable.length > 0"
      variant="info"
      :icon="SYNC_PROBLEMS.unreadable.icon"
      class="hint-row"
    >
      {{ unreadable }}
      <template #actions>
        <PRismButton size="sm" @click="reviewAccess">
          Review access on GitHub
          <ExternalLink class="icon icon--xs" aria-hidden="true" />
        </PRismButton>
      </template>
    </PRismCallout>
  </SettingsGroup>
</template>

<style scoped>
.allowance {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 5px;
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.allowance__bar {
  width: 140px;
  flex: none;
}

.hint-row {
  margin-top: 12px;
}
</style>
