<script setup lang="ts">
import { Archive, ArchiveRestore, ExternalLink, Link, X } from "@lucide/vue";

import type { Row } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import UnravelIcon from "@/components/ui/UnravelIcon.vue";
import { unravelUrl } from "@/lib/links";
import { useToastStore } from "@/stores/toast";
import { openExternal } from "./openExternal";

const props = defineProps<{
  row: Row | null;
  archived: boolean;
}>();

const emit = defineEmits<{
  archive: [];
  close: [];
}>();

const toast = useToastStore();

const archiveLabel = (): string =>
  props.archived ? "Take out of the archive" : "Archive pull request";

function openUnravel(): void {
  if (props.row === null) return;
  openExternal(unravelUrl(props.row));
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
    <span v-if="row !== null" class="detail__ref">{{ row.owner }}/{{ row.repo }} #{{ row.number }}</span>
    <div class="detail__actions">
      <template v-if="row !== null">
        <PRismTooltip text="Copy link" :as-child="true">
          <PRismButton variant="ghost" icon aria-label="Copy link" @click="copyLink">
            <Link class="icon" aria-hidden="true" />
          </PRismButton>
        </PRismTooltip>
        <PRismTooltip :text="archiveLabel()" :as-child="true">
          <PRismButton
            variant="ghost"
            icon
            :aria-label="archiveLabel()"
            @click="emit('archive')"
          >
            <ArchiveRestore v-if="archived" class="icon" aria-hidden="true" />
            <Archive v-else class="icon" aria-hidden="true" />
          </PRismButton>
        </PRismTooltip>
        <PRismTooltip text="Open on Unravel" :as-child="true">
          <PRismButton variant="ghost" icon aria-label="Open on Unravel" @click="openUnravel">
            <UnravelIcon class="unravel-icon" />
          </PRismButton>
        </PRismTooltip>
        <PRismButton size="sm" @click="openExternal(row.url)">
          Open on GitHub
          <ExternalLink class="icon icon--xs" aria-hidden="true" />
        </PRismButton>
      </template>
      <PRismButton variant="ghost" icon aria-label="Close detail pane" @click="emit('close')">
        <X class="icon" aria-hidden="true" />
      </PRismButton>
    </div>
  </div>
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

.unravel-icon {
  width: 16px;
  height: 16px;
  flex: none;
  display: block;
}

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
  font: var(--fs-11) var(--font-mono);
  color: var(--text-mute);
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.detail__actions {
  margin-left: auto;
  display: flex;
  gap: 4px;
  align-items: center;
  flex: none;
}
</style>
