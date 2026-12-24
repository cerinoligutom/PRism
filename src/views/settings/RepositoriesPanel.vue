<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { Lock, RefreshCw } from "@lucide/vue";

import { backend } from "@/api";
import type { Repository } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismIconButton from "@/components/ui/PRismIconButton.vue";
import PRismSearch from "@/components/ui/PRismSearch.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import PRismSwitch from "@/components/ui/PRismSwitch.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { emptyRepositoriesText, repositoryView, trackedNames } from "@/lib/repositories";
import { useAccountsStore } from "@/stores/accounts";
import { useToastStore } from "@/stores/toast";
import SettingsGroup from "@/views/settings/SettingsGroup.vue";
import SettingsOption from "@/views/settings/SettingsOption.vue";
import SettingsOptions from "@/views/settings/SettingsOptions.vue";

const accounts = useAccountsStore();
const toast = useToastStore();

function initialAccountId(): number | null {
  if (accounts.selectedId !== null) return accounts.selectedId;
  return accounts.accounts[0]?.id ?? null;
}

const accountId = ref<number | null>(initialAccountId());
const repositories = ref<Repository[]>([]);
const query = ref("");
const refreshing = ref(false);
let loadSeq = 0;

const search = ref<InstanceType<typeof PRismSearch> | null>(null);

/**
 * What stands under "Tracked". It only changes with a new list or another search:
 * a row that moved on its own switch would put its neighbour under the pointer.
 */
const underTracked = ref<ReadonlySet<string>>(new Set());

function sortIntoGroups(): void {
  underTracked.value = trackedNames(repositories.value);
}

const view = computed(() =>
  repositoryView(repositories.value, query.value, underTracked.value),
);
const groups = computed(() => {
  const { tracked, trackedTotal, others, othersTotal } = view.value;
  const othersTitle = tracked.length > 0 ? "Others" : "Your repositories";
  return [
    { title: "Tracked", total: trackedTotal, repositories: tracked },
    { title: othersTitle, total: othersTotal, repositories: others },
  ].filter((group) => group.repositories.length > 0);
});

const accountOptions = computed(() =>
  accounts.accounts.map((account) => ({
    value: String(account.id),
    label: account.label,
  })),
);

const accountValue = computed(() =>
  accountId.value === null ? "" : String(accountId.value),
);

function sameRepo(a: Pick<Repository, "owner" | "name">, b: Pick<Repository, "owner" | "name">): boolean {
  return (
    a.owner.toLowerCase() === b.owner.toLowerCase() &&
    a.name.toLowerCase() === b.name.toLowerCase()
  );
}

async function askGitHub(seq: number = loadSeq): Promise<void> {
  const id = accountId.value;
  if (id === null || refreshing.value) return;
  refreshing.value = true;
  try {
    const list = await backend.refreshRepositories(id);
    if (seq !== loadSeq) return;
    repositories.value = list;
    sortIntoGroups();
  } catch {
    if (seq === loadSeq) {
      toast.show("Couldn't ask GitHub for your repositories.", { variant: "danger" });
    }
  } finally {
    if (seq === loadSeq) refreshing.value = false;
  }
}

async function loadRepositories(): Promise<void> {
  const id = accountId.value;
  if (id === null) return;
  const seq = ++loadSeq;
  repositories.value = [];
  refreshing.value = false;
  try {
    const list = await backend.listRepositories(id);
    if (seq !== loadSeq) return;
    repositories.value = list;
    sortIntoGroups();
    if (list.length === 0) await askGitHub(seq);
  } catch {
    if (seq === loadSeq) {
      toast.show("Couldn't load your repositories.", { variant: "danger" });
    }
  }
}

function onAccountChange(value: string): void {
  const id = Number(value);
  if (!Number.isInteger(id) || id <= 0 || id === accountId.value) return;
  accountId.value = id;
  void loadRepositories();
}

async function toggleTracked(repo: Repository, tracked: boolean): Promise<void> {
  const id = accountId.value;
  if (id === null) return;
  repositories.value = repositories.value.map((entry) =>
    sameRepo(entry, repo) ? { ...entry, is_tracked: tracked } : entry,
  );
  try {
    await backend.trackRepository(id, repo.owner, repo.name, tracked);
  } catch {
    repositories.value = repositories.value.map((entry) =>
      sameRepo(entry, repo) ? { ...entry, is_tracked: !tracked } : entry,
    );
    toast.show(`Couldn't update ${repo.owner}/${repo.name}.`, { variant: "danger" });
  }
}

async function trackCandidate(): Promise<void> {
  const candidate = view.value.candidate;
  const id = accountId.value;
  if (candidate === null || id === null) return;
  const added: Repository = {
    owner: candidate.owner,
    name: candidate.name,
    is_private: false,
    is_tracked: true,
  };
  repositories.value = [...repositories.value, added];
  sortIntoGroups();
  search.value?.focus();
  try {
    await backend.trackRepository(id, candidate.owner, candidate.name, true);
  } catch {
    repositories.value = repositories.value.filter((entry) => !sameRepo(entry, added));
    toast.show(`Couldn't update ${candidate.slug}.`, { variant: "danger" });
  }
}

onMounted(() => {
  void loadRepositories();
});

watch(query, sortIntoGroups);

watch(
  () => accounts.accounts,
  (list) => {
    if (accountId.value === null && list.length > 0) {
      accountId.value = list[0]?.id ?? null;
      void loadRepositories();
    }
  },
);
</script>

<template>
  <SettingsGroup title="Tracked repositories">
    <template #text>
      Every pull request that involves you is in PRism by itself. Track a repository to also
      see its other open pull requests under Tracked in the sidebar. If it has more than 200,
      you see the 200 updated last.
    </template>
    <div class="find">
      <div class="find__search">
        <PRismSearch
          ref="search"
          v-model="query"
          placeholder="Find a repository, or type owner/name"
          hint="/"
          data-search-input
        />
      </div>
      <PRismSelect
        v-if="accounts.accounts.length > 1"
        :model-value="accountValue"
        :options="accountOptions"
        aria-label="Account"
        @update:model-value="onAccountChange"
      />
      <PRismIconButton
        label="Refresh repositories"
        :busy="refreshing"
        @click="askGitHub()"
      >
        <RefreshCw
          class="icon"
          :class="{ 'icon--spin': refreshing }"
          aria-hidden="true"
        />
      </PRismIconButton>
    </div>

    <SettingsOptions>
      <template v-for="group in groups" :key="group.title">
        <div class="options__title">
          {{ group.title }}<span>{{ group.total }}</span>
        </div>
        <SettingsOption
          v-for="repo in group.repositories"
          :key="`${repo.owner}/${repo.name}`"
          short
        >
          <template #name>
            <span class="repo">{{ repo.owner }}/<b>{{ repo.name }}</b></span>
            <PRismTooltip v-if="repo.is_private" text="Private" :as-child="true">
              <span role="img" aria-label="Private" class="repo-lock">
                <Lock class="icon icon--xs" aria-hidden="true" />
              </span>
            </PRismTooltip>
          </template>
          <template #control>
            <PRismSwitch
              :model-value="repo.is_tracked"
              :aria-label="`Track ${repo.owner}/${repo.name}`"
              @update:model-value="(value) => toggleTracked(repo, value)"
            />
          </template>
        </SettingsOption>
      </template>

      <div v-if="view.hiddenOthers > 0" class="options__more">
        {{ view.hiddenOthers }} more. Search to find them.
      </div>

      <SettingsOption v-if="view.candidate !== null" short>
        <template #name>
          <span class="repo">{{ view.candidate.owner }}/<b>{{ view.candidate.name }}</b></span>
        </template>
        <template #control>
          <PRismButton size="sm" @click="trackCandidate">Track</PRismButton>
        </template>
      </SettingsOption>

      <div v-if="refreshing" class="options__more" role="status">
        Asking GitHub for your repositories
      </div>
      <div v-else-if="groups.length === 0 && view.candidate === null" class="options__more">
        {{ emptyRepositoriesText(query) }}
      </div>
    </SettingsOptions>
  </SettingsGroup>
</template>

<style scoped>
.find {
  display: flex;
  gap: 8px;
  margin-top: 12px;
  align-items: center;
}

.find__search {
  flex: 1;
  min-width: 0;
}

.options__title {
  height: 30px;
  padding: 0 14px;
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  color: var(--text-strong);
  background: var(--bg-1);
  border-bottom: 1px solid var(--border-1);
  display: flex;
  align-items: center;
  gap: 8px;
}

.options__title span {
  font-size: var(--fs-10);
  font-weight: 500;
  color: var(--text-faint);
}

.option + .options__title {
  border-top: 1px solid var(--border-1);
}

.options__more {
  padding: 10px 14px;
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
}

.options__more:not(:first-child) {
  border-top: 1px solid var(--border-1);
}

.repo {
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.repo b {
  font-weight: 500;
  color: var(--text-strong);
}

.repo-lock {
  display: inline-flex;
  color: var(--text-faint);
}
</style>
