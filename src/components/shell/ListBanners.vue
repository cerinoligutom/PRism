<script setup lang="ts">
import { computed, type Component } from "vue";
import { CircleAlert, Clock, CloudOff, EyeOff, ShieldAlert, WifiOff } from "@lucide/vue";

import { backend } from "@/api";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismCallout from "@/components/ui/PRismCallout.vue";
import { formatClock } from "@/lib/format";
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
    switch (main.problem) {
      case "signed_out": {
        const account = accounts.accounts.find((item) =>
          main.accountIds.includes(item.id),
        );
        return {
          kind: "signed_out",
          text:
            account === undefined
              ? "GitHub doesn't accept your sign-in any more."
              : `GitHub doesn't accept ${account.login}'s sign-in any more.`,
        };
      }
      case "offline": {
        const at = latestSync(main.statuses);
        return {
          kind: "offline",
          text:
            at === null
              ? "You're offline. PRism will try again soon."
              : `You're offline. This is how it was at ${formatClock(at)}.`,
        };
      }
      case "outage":
        return {
          kind: "outage",
          text: "GitHub is having a problem. PRism will try again soon.",
        };
      case "rate_limited":
        return {
          kind: "rate_limited",
          text:
            main.resetsAt === null
              ? "GitHub is limiting requests. PRism will try again soon."
              : `GitHub is limiting requests. PRism will continue at ${formatClock(main.resetsAt)}.`,
        };
      case "keychain":
        return {
          kind: "keychain",
          text: "PRism can't read its saved sign-ins from the system keychain. Unlock it and PRism will try again.",
        };
      case "unexpected":
        return {
          kind: "unexpected",
          text: "Something went wrong while syncing. PRism will try again soon.",
        };
      default:
        return null;
    }
  }
  if (sync.unreadable.length > 0) {
    return {
      kind: "unreadable",
      text: `GitHub won't let PRism read ${sync.unreadable.join(", ")}.`,
    };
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
    <PRismCallout :variant="variant">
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
