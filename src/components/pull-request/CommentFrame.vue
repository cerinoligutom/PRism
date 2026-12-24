<script setup lang="ts">
import PRismAvatar from "@/components/ui/PRismAvatar.vue";

const props = withDefaults(
  defineProps<{
    login: string;
    avatarUrl?: string | null;
    headButton?: boolean;
    expanded?: boolean;
    showBody?: boolean;
  }>(),
  {
    avatarUrl: null,
    headButton: false,
    expanded: false,
    showBody: true,
  },
);

const emit = defineEmits<{ toggle: [] }>();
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
      <button
        v-if="props.headButton"
        type="button"
        class="comment__head comment__head--bot"
        :aria-expanded="props.expanded"
        @click="emit('toggle')"
      >
        <b>{{ props.login }}</b>
        <slot name="behind" />
      </button>
      <div v-else class="comment__head">
        <b>{{ props.login }}</b>
        <slot name="behind" />
      </div>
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
  font-size: var(--fs-9);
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

.comment__body {
  margin-top: 2px;
  min-width: 0;
  font-size: var(--fs-12);
  line-height: var(--lh-body);
  color: var(--text);
}
</style>
