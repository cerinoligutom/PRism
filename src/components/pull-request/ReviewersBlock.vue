<script setup lang="ts">
import { Users } from "@lucide/vue";

import type { ReviewerProgress, Row } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import { formatShortTime } from "@/lib/format";

defineProps<{
  reviewers: Row["reviewers"];
  now: number;
}>();

const PROGRESS: Record<ReviewerProgress, { label: string; tone: string }> = {
  pending: { label: "Asked", tone: "" },
  approved: { label: "Approved", tone: "c-approved" },
  changes_requested: { label: "Changes requested", tone: "c-changes" },
  commented: { label: "Commented", tone: "c-open" },
  dismissed: { label: "Dismissed", tone: "c-draft" },
};

function progressInfo(progress: ReviewerProgress): { label: string; tone: string } {
  return PROGRESS[progress];
}
</script>

<template>
  <section id="reviewers" data-jump-section="reviewers" class="block" aria-labelledby="reviewers-title">
    <h3 id="reviewers-title" class="block__head">Reviewers</h3>
    <div class="people">
      <div v-for="entry in reviewers" :key="`${entry.reviewer.kind}:${entry.reviewer.name}`" class="people__row">
        <span v-if="entry.reviewer.kind === 'team'" class="avatar avatar--team">
          <Users class="icon icon--xs" aria-hidden="true" />
        </span>
        <PRismAvatar
          v-else
          :login="entry.reviewer.name || 'unknown'"
          :avatar-url="entry.reviewer.avatar_url"
          size="md"
          :tooltip="entry.reviewer.name || 'Hidden reviewer'"
        />
        <span class="people__name">{{ entry.reviewer.name || "Hidden reviewer" }}</span>
        <span class="people__state" :class="progressInfo(entry.progress).tone">
          {{ progressInfo(entry.progress).label }}
          <span v-if="entry.at !== null" class="status__time">{{ formatShortTime(entry.at, now) }}</span>
        </span>
      </div>
    </div>
  </section>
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

.block {
  margin-top: 22px;
  min-width: 0;
}

.block__head {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0 0 9px;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
}

.people {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
  gap: 2px 18px;
}

@container detail (width >= 860px) {
  .people {
    grid-template-columns: 1fr;
  }
}

.people__row {
  display: flex;
  align-items: center;
  gap: 9px;
  height: 30px;
  font-size: var(--fs-12);
  color: var(--text);
  min-width: 0;
}

.avatar--team {
  border-radius: var(--r-2);
  background: var(--bg-5);
}

.people__name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.people__state {
  margin-left: auto;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: var(--fs-11);
  white-space: nowrap;
}

.status__time {
  font: var(--fs-10) var(--font-mono);
  color: var(--text-faint);
}

.c-approved {
  color: var(--success);
}

.c-changes {
  color: var(--danger);
}

.c-open {
  color: var(--info);
}

.c-draft {
  color: var(--text-faint);
}
</style>
