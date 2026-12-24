<script setup lang="ts">
import { computed, type Component } from "vue";
import { CircleAlert, Clock, CloudOff, EyeOff, ShieldAlert, WifiOff } from "@lucide/vue";

import { backend } from "@/api";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismCallout from "@/components/ui/PRismCallout.vue";
import { syncProblemSentence, unreadableSentence } from "@/lib/syncText";
import { useAccountsStore } from "@/stores/accounts";
import { useSyncStore } from "@/stores/sync";
import { useToastStore } from "@/stores/toast";

type BannerKind =
  | "signed_out"
  | "offline"
  | "outage"
  | "rate_limited"
  | "keychain"
  | "unexpected"
  | "unreadable";

interface Banner {
  readonly kind: BannerKind;
  readonly text: string;
}

const sync = useSyncStore();
const accounts = useAccountsStore();
const toast = useToastStore();

function latestSync(statuses: readonly { last_synced_at: number | null }[]): number | null {
  return statuses.reduce<number | null>((latest, status) => {
    if (status.last_synced_at === null) return latest;
    return latest === null ? status.last_synced_at : Math.max(latest, status.last_synced_at);
  }, null);
}

const banner = computed<Banner | null>(() => {
  const main = sync.mainProblem;
  if (main !== null) {
    const problem = main.problem;
    if (problem === "signed_out") {
      const logins = accounts.accounts
        .filter((item) => main.accountIds.includes(item.id))
        .map((item) => item.login);
      return {
        kind: problem,
        text: syncProblemSentence(problem, { logins }),
      };
    }
    if (problem === "offline") {
      return {
        kind: problem,
        text: syncProblemSentence(problem, { lastSyncedAt: latestSync(main.statuses) }),
      };
    }
    if (problem === "rate_limited") {
      return {
        kind: problem,
        text: syncProblemSentence(problem, { resetsAt: main.resetsAt }),
      };
    }
    return { kind: problem, text: syncProblemSentence(problem) };
  }
  if (sync.unreadable.length > 0) {
    return { kind: "unreadable", text: unreadableSentence(sync.unreadable) };
  }
  return null;
});

const icon = computed<Component>(() => {
  switch (banner.value?.kind) {
    case "signed_out":
    case "keychain":
      return ShieldAlert;
    case "offline":
      return WifiOff;
    case "outage":
      return CloudOff;
    case "rate_limited":
      return Clock;
    case "unreadable":
      return EyeOff;
    default:
      return CircleAlert;
  }
});

const variant = computed<"info" | "warning" | "danger">(() => {
  switch (banner.value?.kind) {
    case "signed_out":
    case "keychain":
    case "unexpected":
      return "danger";
    case "unreadable":
      return "info";
    default:
      return "warning";
  }
});

async function openAccess(): Promise<void> {
  try {
    const url = await backend.githubAccessUrl();
    await backend.openUrl(url);
  } catch {
    toast.show("Couldn't open GitHub.", { variant: "danger" });
  }
}
</script>

<template>
  <div v-if="banner !== null" class="list-banners">
    <PRismCallout class="banner" :variant="variant">
      <template #icon>
        <component :is="icon" class="banner__icon" aria-hidden="true" />
      </template>
      <div class="banner__row">
        <span class="banner__text">{{ banner.text }}</span>
        <PRismButton
          v-if="banner.kind === 'signed_out'"
          size="sm"
          to="/settings/accounts"
        >
          Sign in again
        </PRismButton>
        <PRismButton
          v-if="banner.kind === 'unreadable'"
          size="sm"
          @click="openAccess"
        >
          Review access on GitHub
        </PRismButton>
      </div>
    </PRismCallout>
  </div>
</template>

<style scoped>
.list-banners {
  padding: 10px 16px 10px 20px;
  border-bottom: 1px solid var(--border-1);
  flex: none;
}

/* A button is taller than a line of text, so the icon is centred with both. */
.banner {
  align-items: center;
}

.banner__icon {
  width: 16px;
  height: 16px;
}

.banner__row {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.banner__text {
  flex: 1 1 auto;
  min-width: 0;
  overflow-wrap: anywhere;
}
</style>
