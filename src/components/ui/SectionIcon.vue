<script setup lang="ts">
import { computed, type Component } from "vue";
import {
  CircleCheck,
  Eye,
  GitMerge,
  GitPullRequestDraft,
  Hourglass,
  MessageSquareReply,
  TriangleAlert,
  Users,
} from "@lucide/vue";

import type { Section } from "@/api/types";
import { SECTION_INFO } from "@/lib/sections";

const props = defineProps<{
  section: Section;
}>();

const ICONS: Record<Section, Component> = {
  needs_reply: MessageSquareReply,
  needs_review: Eye,
  needs_action: TriangleAlert,
  ready_to_merge: CircleCheck,
  team_review: Users,
  waiting: Hourglass,
  drafts: GitPullRequestDraft,
  merging: GitMerge,
};

const tone = computed(() => SECTION_INFO[props.section].tone);
</script>

<template>
  <component :is="ICONS[props.section]" class="section-icon" :class="`tone--${tone}`" aria-hidden="true" />
</template>

<style scoped>
.section-icon {
  display: block;
  flex: none;
  width: 16px;
  height: 16px;
  stroke-width: 2.25;
  color: var(--tone);
}
</style>
