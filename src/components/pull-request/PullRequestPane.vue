<script setup lang="ts">
import { computed } from "vue";
import { Archive, ExternalLink, Link, X } from "@lucide/vue";

import { backend } from "@/api";
import type { Label, PullRequestKey, Row } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { formatShortTime, statusInfo } from "@/lib/format";
import { useInboxStore } from "@/stores/inbox";
import { useToastStore } from "@/stores/toast";

const props = defineProps<{
  pullRequest: PullRequestKey;
  /** The ask it was opened at. */
  ask: string | null;
  /** From the list. Null when it isn't in the inbox, for example in the archive. */
  row: Row | null;
}>();

const inbox = useInboxStore();
const toast = useToastStore();
const open = useOpenPullRequest();
const now = useNowSeconds();

const author = computed(() => props.row?.author?.login ?? "unknown");

function labelStyle(label: Label): string {
  return `--label: #${label.color}`;
}

async function copyLink(url: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(url);
    toast.show("Link copied", { variant: "success" });
  } catch {
    toast.show("Couldn't copy the link.", { variant: "danger" });
  }
}

async function archive(): Promise<void> {
  if (await inbox.archive([props.pullRequest])) await open.close();
}
</script>

<template>
  <aside class="detail" aria-label="Pull request">
    <div class="detail__bar">
      <span v-if="row !== null" class="detail__ref">{{ row.owner }}/{{ row.repo }} #{{ row.number }}</span>
      <div class="detail__actions">
        <template v-if="row !== null">
          <PRismButton variant="ghost" icon aria-label="Copy link" @click="copyLink(row.url)">
            <Link class="icon" aria-hidden="true" />
          </PRismButton>
          <PRismButton variant="ghost" icon aria-label="Archive pull request" @click="archive">
            <Archive class="icon" aria-hidden="true" />
          </PRismButton>
          <PRismButton size="sm" @click="backend.openUrl(row.url)">
            Open on GitHub
            <ExternalLink class="icon icon--xs" aria-hidden="true" />
          </PRismButton>
        </template>
        <PRismButton variant="ghost" icon aria-label="Close detail pane" @click="open.close()">
          <X class="icon" aria-hidden="true" />
        </PRismButton>
      </div>
    </div>
    <div v-if="row !== null" class="detail__scroll scroll">
      <h2 class="detail__title">{{ row.title }}</h2>
      <div class="detail__meta">
        <span class="pill" :class="`pill--${statusInfo(row.status).tone}`">
          {{ statusInfo(row.status).label }} {{ formatShortTime(row.status_since, now) }} ago
        </span>
        <span class="detail__author">
          <PRismAvatar
            :login="author"
            :avatar-url="row.author?.avatar_url ?? null"
            size="sm"
            :tooltip="null"
          />
          {{ author }}
        </span>
        <span class="mono detail__branches">
          <span>{{ row.head_branch }}</span>
          <span aria-hidden="true">&rarr;</span>
          <span>{{ row.base_branch }}</span>
        </span>
        <span class="mono">
          <span class="add">+{{ row.additions }}</span>
          <span class="del">-{{ row.deletions }}</span>
        </span>
        <span>{{ row.changed_files }} {{ row.changed_files === 1 ? "file" : "files" }}</span>
        <span
          v-for="label in row.labels"
          :key="label.name"
          class="label"
          :style="labelStyle(label)"
        >
          {{ label.name }}
        </span>
      </div>
    </div>
  </aside>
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

.detail {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  border-left: 1px solid var(--border-2);
  background: var(--bg-1);
  container: detail / inline-size;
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
  font-family: var(--font-mono);
  font-size: var(--fs-11);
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

.detail__scroll {
  overflow: auto;
  flex: 1;
  min-height: 0;
  padding: 18px 20px 40px;
}

.detail__title {
  font-size: var(--fs-20);
  line-height: 1.3;
  font-weight: 600;
  color: var(--text-strong);
  text-wrap: pretty;
  overflow-wrap: anywhere;
}

.detail__meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 10px;
  margin-top: 9px;
  font-size: var(--fs-12);
  color: var(--text-mute);
}

.detail__author {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
}

.detail__branches {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
  overflow-wrap: anywhere;
}

.pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  height: 22px;
  padding: 0 9px;
  border-radius: var(--r-pill);
  font-size: var(--fs-11);
  font-weight: 600;
  white-space: nowrap;
}

.pill--open {
  background: var(--info-bg);
  color: var(--info);
}

.pill--changes {
  background: var(--danger-bg);
  color: var(--danger);
}

.pill--approved {
  background: var(--success-bg);
  color: var(--success);
}

.pill--queued {
  background: var(--warning-bg);
  color: var(--warning);
}

.pill--merged {
  background: var(--merged-bg);
  color: var(--merged);
}

.pill--draft,
.pill--closed {
  background: var(--bg-4);
  color: var(--text-mute);
}

.mono {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
}

.add {
  color: var(--success);
}

.del {
  color: var(--danger);
}

.label {
  flex: none;
  display: inline-flex;
  align-items: center;
  height: 17px;
  padding: 0 7px;
  border-radius: var(--r-pill);
  font-size: var(--fs-10);
  font-weight: 500;
  color: color-mix(in oklab, var(--label), var(--text-strong) 45%);
  background: color-mix(in oklab, var(--label) 16%, transparent);
}
</style>
