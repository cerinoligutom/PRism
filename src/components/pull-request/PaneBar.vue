<script setup lang="ts">
import { Archive, ArchiveRestore, ExternalLink, Link, X } from "@lucide/vue";

import type { Row } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismIconButton from "@/components/ui/PRismIconButton.vue";
import UnravelIcon from "@/components/ui/UnravelIcon.vue";
import { useOpenLink } from "@/composables/useOpenLink";
import { unravelUrl } from "@/lib/links";
import { useToastStore } from "@/stores/toast";

const props = defineProps<{
  row: Row | null;
  archived: boolean;
}>();

const emit = defineEmits<{
  archive: [];
  close: [];
}>();

const toast = useToastStore();
const { openLink } = useOpenLink();

const archiveLabel = (): string =>
  props.archived ? "Take out of the archive" : "Archive";

function openUnravel(): void {
  if (props.row === null) return;
  void openLink(unravelUrl(props.row));
}

async function copyLink(): Promise<void> {
  if (props.row === null) return;
  try {
    await navigator.clipboard.writeText(props.row.url);
    toast.show("Link copied", { variant: "success" });
  } catch {
    toast.show("Couldn't copy the link.", { variant: "danger" });
  }
}
</script>

<template>
  <div class="detail__bar">
    <span v-if="row !== null" class="detail__ref">{{ row.owner }}/{{ row.repo }} <span class="detail__number">#{{ row.number }}</span></span>
    <div class="detail__actions">
      <template v-if="row !== null">
        <PRismIconButton label="Copy link" @click="copyLink">
          <Link class="icon" aria-hidden="true" />
        </PRismIconButton>
        <PRismIconButton :label="archiveLabel()" @click="emit('archive')">
          <ArchiveRestore v-if="archived" class="icon" aria-hidden="true" />
          <Archive v-else class="icon" aria-hidden="true" />
        </PRismIconButton>
        <PRismIconButton label="Open on Unravel" @click="openUnravel">
          <UnravelIcon class="icon icon--filled" />
        </PRismIconButton>
        <PRismButton @click="openLink(row.url)">
          Open on GitHub
          <ExternalLink class="icon icon--xs" aria-hidden="true" />
        </PRismButton>
      </template>
      <PRismIconButton label="Close" shortcut="Esc" @click="emit('close')">
        <X class="icon" aria-hidden="true" />
      </PRismIconButton>
    </div>
  </div>
</template>

<style scoped>
.detail__bar {
  display: flex;
  align-items: center;
  gap: 4px;
  height: 52px;
  padding: 0 10px 0 20px;
  border-bottom: 1px solid var(--border-1);
  flex: none;
}

.detail__ref {
  font-family: var(--font-sans);
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  color: var(--text-mute);
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.detail__number {
  font-variant-numeric: tabular-nums;
}

.detail__actions {
  margin-left: auto;
  display: flex;
  gap: 4px;
  align-items: center;
  flex: none;
}
</style>
