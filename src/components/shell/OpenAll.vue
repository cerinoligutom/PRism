<script setup lang="ts">
import { computed, ref, type Component } from "vue";

import { backend } from "@/api";
import type { Row } from "@/api/types";
import GitHubIcon from "@/components/ui/GitHubIcon.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismConfirmDialog from "@/components/ui/PRismConfirmDialog.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import UnravelIcon from "@/components/ui/UnravelIcon.vue";
import { unravelUrl } from "@/lib/links";
import { useToastStore } from "@/stores/toast";

interface OpenTarget {
  readonly id: "unravel" | "github";
  readonly name: string;
  readonly icon: Component;
  readonly address: (row: Row) => string;
}

const TARGETS: readonly OpenTarget[] = [
  {
    id: "unravel",
    name: "Unravel",
    icon: UnravelIcon,
    address: (row) => unravelUrl(row),
  },
  {
    id: "github",
    name: "GitHub",
    icon: GitHubIcon,
    address: (row) => row.url,
  },
];

const MAX_UNASKED_ADDRESSES = 15;

interface TargetOption {
  readonly target: OpenTarget;
  readonly addresses: readonly string[];
  readonly label: string;
}

const props = defineProps<{
  rows: readonly Row[];
}>();

const toast = useToastStore();
const opening = ref(false);
const asking = ref(false);
/** What the question is about. It stays after the answer, so the title doesn't change while the dialog fades. */
const asked = ref<readonly string[]>([]);

function uniqueAddresses(target: OpenTarget): string[] {
  const seen = new Set<string>();
  const addresses: string[] = [];
  for (const row of props.rows) {
    const address = target.address(row);
    if (seen.has(address)) continue;
    seen.add(address);
    addresses.push(address);
  }
  return addresses;
}

function labelFor(name: string, count: number): string {
  return count === 1 ? `Open on ${name}` : `Open all ${count} on ${name}`;
}

const options = computed<TargetOption[]>(() =>
  TARGETS.map((target) => {
    const addresses = uniqueAddresses(target);
    return { target, addresses, label: labelFor(target.name, addresses.length) };
  }),
);

async function openAddresses(addresses: readonly string[]): Promise<void> {
  if (opening.value) return;
  opening.value = true;
  try {
    for (const address of addresses) {
      try {
        await backend.openUrl(address);
      } catch {
        const message =
          addresses.length === 1
            ? "Couldn't open the link."
            : "Couldn't open the links.";
        toast.show(message, { variant: "danger" });
        return;
      }
    }
  } finally {
    opening.value = false;
  }
}

function onClick(option: TargetOption): void {
  if (opening.value || asking.value) return;
  if (option.addresses.length > MAX_UNASKED_ADDRESSES) {
    asked.value = option.addresses;
    asking.value = true;
    return;
  }
  void openAddresses(option.addresses);
}

function onConfirm(): void {
  asking.value = false;
  void openAddresses(asked.value);
}
</script>

<template>
  <div v-if="props.rows.length > 0" class="open-all">
    <PRismTooltip
      v-for="option in options"
      :key="option.target.id"
      :text="option.label"
      :as-child="true"
    >
      <PRismButton
        variant="ghost"
        size="sm"
        icon
        class="open-all__button"
        :data-open-all="option.target.id"
        :aria-label="option.label"
        @click="onClick(option)"
      >
        <component :is="option.target.icon" class="icon icon--sm icon--filled" />
      </PRismButton>
    </PRismTooltip>
  </div>
  <PRismConfirmDialog
    v-if="asked.length > 0"
    v-model:open="asking"
    :title="`Open ${asked.length} pull requests?`"
    confirm-label="Open all"
    @confirm="onConfirm"
  >
    <template #description>Each one opens in a browser tab of its own.</template>
  </PRismConfirmDialog>
</template>

<style scoped>
.open-all {
  display: inline-flex;
  align-items: center;
  gap: 2px;
}

.open-all__button.btn-ghost {
  color: var(--text-faint);
}

.open-all__button.btn-ghost:hover:not(:disabled) {
  color: var(--text);
}
</style>
