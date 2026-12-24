<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { Lock, Plus, RefreshCw, Search } from "@lucide/vue";

import { backend } from "@/api";
import type { Repository } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismInput from "@/components/ui/PRismInput.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import PRismSwitch from "@/components/ui/PRismSwitch.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { repositoryView } from "@/lib/repositories";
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

const view = computed(() => repositoryView(repositories.value, query.value));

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
      see the rest of its open pull requests, under Tracked in the sidebar.
    </template>
    <div class="find">
      <div class="search">
        <Search class="icon icon--sm" aria-hidden="true" />
        <PRismInput
          v-model="query"
          placeholder="Find a repository, or type owner/name"
          aria-label="Find a repository, or type owner/name"
          :spellcheck="false"
        />
      </div>
      <PRismSelect
        v-if="accounts.accounts.length > 1"
        :model-value="accountValue"
        :options="accountOptions"
        aria-label="Account"
        @update:model-value="onAccountChange"
      />
      <PRismTooltip text="Refresh repositories" as-child>
        <PRismButton
          variant="ghost"
          icon
          aria-label="Refresh repositories"
          :disabled="refreshing"
          :aria-busy="refreshing"
          @click="askGitHub()"
        >
          <RefreshCw class="icon icon--sm" aria-hidden="true" />
        </PRismButton>
      </PRismTooltip>
    </div>

    <SettingsOptions>
      <template v-if="view.tracked.length > 0 || view.others.length > 0 || view.candidate !== null">
        <div class="options__title">
          Tracked<span>{{ view.trackedTotal }}</span>
        </div>
        <SettingsOption
          v-for="repo in view.tracked"
          :key="`tracked-${repo.owner}/${repo.name}`"
          short
        >
          <template #name>
            <span class="repo">{{ repo.owner }}/<b>{{ repo.name }}</b></span>
            <Lock v-if="repo.is_private" class="icon icon--xs repo-lock" aria-hidden="true" />
          </template>
          <template #control>
            <PRismSwitch
              :model-value="repo.is_tracked"
              :aria-label="`Track ${repo.owner}/${repo.name}`"
              @update:model-value="(value) => toggleTracked(repo, value)"
            />
          </template>
        </SettingsOption>

        <div class="options__title">
          Others<span>{{ view.othersTotal }}</span>
        </div>
        <SettingsOption
          v-for="repo in view.others"
          :key="`other-${repo.owner}/${repo.name}`"
          short
        >
          <template #name>
            <span class="repo">{{ repo.owner }}/<b>{{ repo.name }}</b></span>
            <Lock v-if="repo.is_private" class="icon icon--xs repo-lock" aria-hidden="true" />
          </template>
          <template #control>
            <PRismSwitch
              :model-value="repo.is_tracked"
              :aria-label="`Track ${repo.owner}/${repo.name}`"
              @update:model-value="(value) => toggleTracked(repo, value)"
            />
          </template>
        </SettingsOption>

        <div v-if="view.hiddenOthers > 0" class="options__more">
          {{ view.hiddenOthers }} more. Search to find them.
        </div>

        <div v-if="view.candidate !== null" class="option option--short">
          <Plus class="icon" aria-hidden="true" />
          <div class="option__main">
            <div class="option__name">
              <button type="button" class="track-button" @click="trackCandidate">
                Track {{ view.candidate.slug }}
              </button>
            </div>
          </div>
          <div class="option__control"></div>
        </div>
      </template>
      <div v-if="refreshing" class="options__more" role="status">
        Asking GitHub for your repositories
      </div>
    </SettingsOptions>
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

.icon--sm {
  width: 14px;
  height: 14px;
}

.icon--xs {
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}

.find {
  display: flex;
  gap: 8px;
  margin-top: 12px;
  align-items: center;
}

.search {
  position: relative;
  flex: 1;
  min-width: 0;
}

.search .icon {
  position: absolute;
  left: 9px;
  top: 7px;
  color: var(--text-faint);
  z-index: 1;
  pointer-events: none;
}

.search :deep(.input) {
  padding-left: 30px;
}

.options__title {
  padding: 8px 14px 6px;
  font-size: var(--fs-10);
  font-weight: 600;
  color: var(--text-faint);
  background: var(--bg-1);
  border-bottom: 1px solid var(--border-1);
  display: flex;
  gap: 6px;
}

.option + .options__title {
  border-top: 1px solid var(--border-1);
}

.options__more {
  padding: 10px 14px;
  font-size: var(--fs-11);
  color: var(--text-faint);
  border-top: 1px solid var(--border-1);
}

.repo {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.repo b {
  font-weight: 500;
  color: var(--text-strong);
}

.repo-lock {
  color: var(--text-faint);
}

.option {
  display: flex;
  align-items: center;
  gap: 12px;
  min-height: 52px;
  padding: 8px 14px;
}

.option + .option {
  border-top: 1px solid var(--border-1);
}

.option > .icon {
  color: var(--text-faint);
}

.option__main {
  flex: 1 1 auto;
  min-width: 0;
}

.option__name {
  font-size: var(--fs-12);
  font-weight: 500;
  color: var(--text-strong);
  display: flex;
  align-items: center;
  gap: 7px;
}

.option__control {
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.option--short {
  min-height: 40px;
  padding-block: 5px;
}

.track-button {
  border: 0;
  padding: 0;
  background: none;
  font: inherit;
  color: var(--accent-strong);
  cursor: pointer;
}

.track-button:hover {
  text-decoration: underline;
}
</style>
