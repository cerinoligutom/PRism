<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import {
  Archive,
  ExternalLink,
  EyeOff,
  RefreshCw,
  ShieldAlert,
} from "@lucide/vue";

import { backend } from "@/api";
import type { Account, SyncStatus } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import { usePlatformModifier } from "@/composables/usePlatformModifier";
import { archiveDaysChoices, syncIntervalChoices } from "@/lib/settingsChoices";
import {
  allowancePercent,
  allowanceText,
  isLowAllowance,
  syncNowStatusText,
  unreadableSentence,
} from "@/lib/syncText";
import { useAccountsStore } from "@/stores/accounts";
import { useSettingsStore } from "@/stores/settings";
import { useSyncStore } from "@/stores/sync";
import { useToastStore } from "@/stores/toast";
import SettingsGroup from "@/views/settings/SettingsGroup.vue";
import SettingsOption from "@/views/settings/SettingsOption.vue";
import SettingsOptions from "@/views/settings/SettingsOptions.vue";

interface AccountRow {
  readonly account: Account;
  readonly status: SyncStatus | null;
  readonly problem: SyncStatus["problem"];
  readonly statusText: string;
  readonly budget: SyncStatus["budget"];
  readonly percent: number;
  readonly low: boolean;
  readonly allowance: string;
}

const accounts = useAccountsStore();
const settings = useSettingsStore();
const sync = useSyncStore();
const toast = useToastStore();
const modifier = usePlatformModifier();

const now = ref(Math.floor(Date.now() / 1000));
let timer: number | null = null;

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

const rows = computed<AccountRow[]>(() =>
  accounts.accounts.map((account) => {
    const status =
      sync.statuses.find((entry) => entry.account_id === account.id) ?? null;
    const budget = status?.budget ?? null;
    return {
      account,
      status,
      problem: status?.problem ?? null,
      statusText:
        status === null
          ? "Not synced yet"
          : syncNowStatusText(status, account.login, now.value),
      budget,
      percent: budget === null ? 0 : allowancePercent(budget),
      low: budget !== null && isLowAllowance(budget),
      allowance: budget === null ? "" : allowanceText(budget),
    };
  }),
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
  try {
    const url = await backend.githubAccessUrl();
    await backend.openUrl(url);
  } catch {
    toast.show("Couldn't open GitHub.", { variant: "danger" });
  }
}

onMounted(() => {
  if (typeof window === "undefined") return;
  timer = window.setInterval(() => {
    now.value = Math.floor(Date.now() / 1000);
  }, 1000);
});

onBeforeUnmount(() => {
  if (timer !== null) window.clearInterval(timer);
  timer = null;
});
</script>

<template>
  <SettingsGroup title="Sync">
    <SettingsOptions>
      <SettingsOption
        :icon="RefreshCw"
        name="Look for changes on GitHub"
        :text="`Also when you come back to PRism, and with ${modifier}R`"
      >
        <template #control>
          <PRismSelect
            :model-value="String(settings.settings.sync_seconds)"
            :options="syncSeconds"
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
            aria-label="Archive merged and closed pull requests"
            @update:model-value="setArchiveDays"
          />
        </template>
      </SettingsOption>
    </SettingsOptions>
  </SettingsGroup>

  <SettingsGroup title="Now">
    <template #side>
      <PRismButton size="sm" @click="sync.syncNow()">
        <RefreshCw class="icon icon--xs" aria-hidden="true" />
        Sync now
      </PRismButton>
    </template>
    <SettingsOptions>
      <div v-for="row in rows" :key="row.account.id" class="account">
        <span class="account__avatar">
          <PRismAvatar
            :login="row.account.login"
            :avatar-url="row.account.avatar_url"
            size="lg"
            tooltip=""
          />
        </span>
        <div class="account__main">
          <div class="account__name account__name--row">{{ row.account.label }}</div>
          <div
            class="account__line"
            :class="{ 'account__line--danger': row.problem !== null }"
          >
            <ShieldAlert
              v-if="row.problem !== null"
              class="icon icon--xs"
              aria-hidden="true"
            />
            <span>{{ row.statusText }}</span>
          </div>
          <div v-if="row.budget !== null" class="allowance">
            <span
              class="allowance__bar"
              role="progressbar"
              aria-label="GitHub allowance"
              :aria-valuemin="0"
              :aria-valuemax="100"
              :aria-valuenow="Math.round(row.percent)"
            >
              <i
                :class="{ 'allowance__bar--warning': row.low }"
                :style="{ width: `${row.percent}%` }"
              ></i>
            </span>
            <span>{{ row.allowance }}</span>
          </div>
        </div>
        <PRismButton
          v-if="row.problem === 'signed_out'"
          size="sm"
          to="/settings/accounts"
        >
          Sign in again
        </PRismButton>
      </div>
    </SettingsOptions>
    <div v-if="sync.unreadable.length > 0" class="callout callout--info hint-row">
      <EyeOff class="icon" aria-hidden="true" />
      <span>{{ unreadable }}</span>
      <PRismButton size="sm" @click="reviewAccess">
        Review access on GitHub
        <ExternalLink class="icon icon--xs" aria-hidden="true" />
      </PRismButton>
    </div>
  </SettingsGroup>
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

.account__main {
  flex: 1 1 auto;
  min-width: 0;
}

.account__name {
  font-size: var(--fs-13);
  font-weight: 600;
  color: var(--text-strong);
}

.account__name--row {
  font-size: var(--fs-12);
}

.account__line {
  font-size: var(--fs-11);
  color: var(--text-faint);
  display: flex;
  align-items: center;
  gap: 6px;
}

.account__line--danger {
  color: var(--danger);
}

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
  height: 4px;
  border-radius: 2px;
  background: var(--bg-5);
  overflow: hidden;
  flex: none;
}

.allowance__bar i {
  display: block;
  height: 100%;
  background: var(--success);
  border-radius: 2px;
}

.allowance__bar i.allowance__bar--warning {
  background: var(--warning);
}

.callout {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 9px 12px;
  border-radius: var(--r-3);
  font-size: var(--fs-12);
  line-height: 1.45;
  background: var(--warning-bg);
  color: var(--text);
}

.callout > .icon {
  color: var(--warning);
}

.callout--info {
  background: var(--info-bg);
}

.callout--info > .icon {
  color: var(--info);
}

.callout .btn {
  margin-left: auto;
  flex: none;
}

.hint-row {
  margin-top: 12px;
}
</style>
