<script lang="ts">
export interface JumpBarLink {
  readonly id: string;
  readonly label: string;
  readonly ariaLabel?: string | null;
}
</script>

<script setup lang="ts" generic="T extends JumpBarLink">
const props = defineProps<{
  links: readonly T[];
  active: string | null;
  /** The `aria-label` of the navigation. */
  label: string;
}>();

const emit = defineEmits<{
  jump: [id: string];
}>();
</script>

<template>
  <nav class="jump" :aria-label="props.label">
    <a
      v-for="link in props.links"
      :key="link.id"
      :href="`#${link.id}`"
      :class="{ on: props.active === link.id }"
      :aria-current="props.active === link.id ? 'location' : undefined"
      :aria-label="link.ariaLabel ?? undefined"
      @click.prevent="emit('jump', link.id)"
    >
      {{ link.label }}
      <slot :link="link" />
    </a>
  </nav>
</template>

<style scoped>
.jump {
  position: sticky;
  z-index: 3;
  display: flex;
  gap: 2px;
  background: var(--bg-1);
  border-bottom: 1px solid var(--border-1);
  overflow-x: auto;
}

.jump::-webkit-scrollbar {
  display: none;
}

.jump a {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 4px 8px;
  border-radius: var(--r-2);
  font-size: var(--fs-11);
  color: var(--text-mute);
  white-space: nowrap;
  text-decoration: none;
  cursor: pointer;
}

.jump a:hover {
  background: var(--bg-3);
}

.jump a.on {
  background: var(--bg-3);
  color: var(--text-strong);
}

@media (prefers-reduced-motion: reduce) {
  .jump a {
    transition: none;
  }
}
</style>
