<script setup lang="ts">
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import LineChevron from "./LineChevron.vue";

const props = withDefaults(
  defineProps<{
    login: string;
    avatarUrl?: string | null;
    time?: string | null;
    isNew?: boolean;
    headButton?: boolean;
    expanded?: boolean;
    showBody?: boolean;
  }>(),
  {
    avatarUrl: null,
    time: null,
    isNew: false,
    headButton: false,
    expanded: false,
    showBody: true,
  },
);

const emit = defineEmits<{ toggle: [] }>();

function onHeadClick(): void {
  if (props.headButton) emit("toggle");
}
</script>

<template>
  <div class="comment">
    <PRismAvatar
      class="comment__avatar"
      :login="props.login"
      :avatar-url="props.avatarUrl"
      size="md"
      :tooltip="props.login"
    />
    <div class="comment__main">
      <component
        :is="props.headButton ? 'button' : 'div'"
        :type="props.headButton ? 'button' : undefined"
        class="comment__head"
        :class="{ 'comment__head--bot': props.headButton }"
        :aria-expanded="props.headButton ? props.expanded : undefined"
        @click="onHeadClick"
      >
        <b>{{ props.login }}</b>
        <span v-if="props.time !== null" class="comment__time">{{ props.time }}</span>
        <slot name="behind" />
        <span v-if="props.isNew" class="new-tag">New</span>
        <LineChevron
          v-if="props.headButton"
          class="comment__chevron"
          :open="props.expanded"
        />
      </component>
      <div v-if="props.showBody && $slots.default" class="comment__body">
        <slot />
      </div>
    </div>
  </div>
</template>

<style scoped>
.comment {
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr);
  gap: 9px;
  padding: 11px 12px;
}

.comment + .comment {
  border-top: 1px solid var(--border-1);
}

.comment__avatar {
  width: 22px;
  height: 22px;
}

.comment__main {
  min-width: 0;
}

.comment__head {
  display: flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.comment__head b {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-strong);
  font-weight: 600;
}

.comment__head--bot {
  width: 100%;
  padding: 0;
  border: 0;
  background: none;
  font: inherit;
  font-size: var(--fs-11);
  text-align: left;
  cursor: pointer;
  overflow: hidden;
  white-space: nowrap;
}

.comment__head--bot:hover {
  color: var(--text-mute);
}

.comment__chevron {
  margin-left: -3px;
}

.comment__time {
  flex: none;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.new-tag {
  flex: none;
  font-size: var(--fs-10);
  font-weight: 600;
  color: var(--accent-strong);
}

.comment__body {
  margin-top: 2px;
  min-width: 0;
  font-size: var(--fs-12);
  line-height: var(--lh-body);
  color: var(--text);
}
</style>
