<script setup lang="ts">
import { computed, ref } from "vue";
import { ExternalLink } from "@lucide/vue";

import type { Row } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismConfirmDialog from "@/components/ui/PRismConfirmDialog.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useOpenLink } from "@/composables/useOpenLink";

const MAX_UNASKED_ADDRESSES = 15;

const props = defineProps<{
  rows: readonly Row[];
}>();

const { openLink } = useOpenLink();
const opening = ref(false);
const asking = ref(false);
/** What the question is about. It stays after the answer, so the title doesn't change while the dialog fades. */
const asked = ref<readonly string[]>([]);

/** Two accounts can have the same pull request. */
const addresses = computed<readonly string[]>(() => [
  ...new Set(props.rows.map((row) => row.url)),
]);

const label = computed(() =>
  addresses.value.length === 1
    ? "Open on GitHub"
    : `Open all ${addresses.value.length} on GitHub`,
);
const words = computed(() => (addresses.value.length === 1 ? "Open" : "Open all"));

async function openAddresses(toOpen: readonly string[]): Promise<void> {
  if (opening.value) return;
  opening.value = true;
  try {
    for (const address of toOpen) {
      if (!(await openLink(address))) return;
    }
  } finally {
    opening.value = false;
  }
}

function onClick(): void {
  if (opening.value || asking.value) return;
  if (addresses.value.length > MAX_UNASKED_ADDRESSES) {
    asked.value = addresses.value;
    asking.value = true;
    return;
  }
  void openAddresses(addresses.value);
}

function onConfirm(): void {
  asking.value = false;
  void openAddresses(asked.value);
}
</script>

<template>
  <PRismTooltip v-if="props.rows.length > 0" :text="label" :as-child="true">
    <PRismButton
      variant="ghost"
      size="sm"
      :aria-label="label"
      data-open-all
      @click="onClick"
    >
      <span class="open-all__word">{{ words }}</span>
      <ExternalLink class="icon icon--xs" aria-hidden="true" />
    </PRismButton>
  </PRismTooltip>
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
/* Below this the longest name of a section would be cut. */
@container list (width < 430px) {
  .open-all__word {
    display: none;
  }
}
</style>
