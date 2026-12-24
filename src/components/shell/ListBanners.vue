<script setup lang="ts">
import { computed } from "vue";
import { ExternalLink } from "@lucide/vue";

import PRismButton from "@/components/ui/PRismButton.vue";
import PRismCallout from "@/components/ui/PRismCallout.vue";
import { useOpenLink } from "@/composables/useOpenLink";
import { SYNC_PROBLEMS, type SyncProblemKind } from "@/lib/syncProblems";
import { syncProblemSentence, unreadableSentence } from "@/lib/syncText";
import { useAccountsStore } from "@/stores/accounts";
import { useSyncStore } from "@/stores/sync";

interface Banner {
  readonly kind: SyncProblemKind;
  readonly text: string;
}

const sync = useSyncStore();
const accounts = useAccountsStore();
const { openGitHubAccess } = useOpenLink();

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

const look = computed(() =>
  banner.value === null ? null : SYNC_PROBLEMS[banner.value.kind],
);

async function openAccess(): Promise<void> {
  await openGitHubAccess();
}
</script>

<template>
  <div v-if="banner !== null && look !== null" class="list-banners">
    <PRismCallout :variant="look.tone" :icon="look.icon">
      {{ banner.text }}
      <template #actions>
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
          <ExternalLink class="icon icon--xs" aria-hidden="true" />
        </PRismButton>
      </template>
    </PRismCallout>
  </div>
</template>

<style scoped>
.list-banners {
  padding: 10px 16px 10px 20px;
  border-bottom: 1px solid var(--border-1);
  flex: none;
}
</style>
