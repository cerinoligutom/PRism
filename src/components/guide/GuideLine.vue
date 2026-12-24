<script setup lang="ts">
import GuideText from "@/components/guide/GuideText.vue";

const props = defineProps<{
  text: string;
  /** For a sample without words, for screen readers. */
  short?: string;
}>();
</script>

<template>
  <div class="box__line">
    <dt class="box__term">
      <slot />
      <span v-if="props.short !== undefined" class="sr-only">{{ props.short }}</span>
    </dt>
    <dd class="box__desc"><GuideText :text="props.text" /></dd>
  </div>
</template>

<style scoped>
.box__line {
  display: contents;
}

.box__term {
  display: flex;
  align-items: center;
  gap: 6px;
  /* As high as one line of the text beside it, so that every sign stands level with its first line. */
  height: 30px;
  margin: 0;
  font-size: var(--fs-12);
  line-height: 18px;
  color: var(--text-strong);
  white-space: nowrap;
}

.box__term :deep(b) {
  font-weight: 600;
  color: var(--text-strong);
}

.box__desc {
  min-width: 0;
  margin: 0;
  padding: 6px 0;
  font-size: var(--fs-12);
  line-height: 18px;
  color: var(--text-mute);
}

.box__desc :deep(b) {
  font-weight: 600;
  color: var(--text-strong);
}
</style>
