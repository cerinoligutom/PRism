<script setup lang="ts">
import { computed } from "vue";
import { Check, MessageSquare, Users, X } from "@lucide/vue";

import type { ReviewerState } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";

const props = defineProps<{
  state: ReviewerState;
}>();

const team = computed(() => props.state.reviewer.kind === "team");
const waiting = computed(
  () => props.state.progress === "pending" || props.state.progress === "dismissed",
);
</script>

<template>
  <span
    class="face"
    :class="{ 'face--you': props.state.is_you, 'face--waiting': waiting }"
    aria-hidden="true"
  >
    <span v-if="team" class="avatar face__team">
      <Users class="face__team-icon" aria-hidden="true" />
    </span>
    <PRismAvatar
      v-else
      :login="props.state.reviewer.name"
      :avatar-url="props.state.reviewer.avatar_url"
      size="md"
      :tooltip="null"
    />
    <span
      v-if="props.state.progress === 'approved'"
      class="face__mark face__mark--go"
    >
      <Check aria-hidden="true" />
    </span>
    <span
      v-else-if="props.state.progress === 'changes_requested'"
      class="face__mark face__mark--stop"
    >
      <X aria-hidden="true" />
    </span>
    <span v-else-if="props.state.progress === 'commented'" class="face__mark">
      <MessageSquare aria-hidden="true" />
    </span>
  </span>
</template>

<style scoped>
.face {
  position: relative;
  display: inline-flex;
  flex: none;
  width: var(--face, 20px);
  height: var(--face, 20px);
}

.face :deep(.avatar) {
  width: var(--face, 20px);
  height: var(--face, 20px);
  border: 0;
  font-size: calc(var(--face, 20px) * 0.45);
}

.face--waiting :deep(.avatar) {
  opacity: 0.4;
}

.face--waiting .face__team {
  opacity: 0.7;
}

.face__team {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--r-2);
  background: var(--bg-5);
  color: var(--text-mute);
}

.face__team-icon {
  display: block;
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}

.face--you::before {
  content: "";
  position: absolute;
  inset: calc(-1 * var(--face-ring, 3px));
  border: 1.5px solid var(--accent);
  border-radius: 50%;
}

.face__mark {
  position: absolute;
  right: -5px;
  bottom: -3px;
  display: grid;
  place-items: center;
  width: var(--face-badge, 12px);
  height: var(--face-badge, 12px);
  border-radius: 50%;
  background: var(--surface, var(--bg-1));
  box-shadow: 0 0 0 1px var(--surface, var(--bg-1));
  color: var(--info);
}

.face__mark svg {
  display: block;
  width: 9px;
  height: 9px;
  stroke-width: 4;
}

.face__mark--go {
  background: var(--success);
  color: var(--bg-1);
}

.face__mark--go svg {
  width: 8px;
  height: 8px;
  stroke-width: 5;
}

.face__mark--stop {
  background: var(--danger);
  color: var(--bg-1);
}

.face__mark--stop svg {
  width: 8px;
  height: 8px;
  stroke-width: 4.5;
}
</style>
