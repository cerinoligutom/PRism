<script setup lang="ts">
const props = withDefaults(
  defineProps<{
    head?: string;
    foot?: string;
    /** `plain` hands the body over without a `dl` around it. */
    body?: "lines" | "plain";
  }>(),
  { body: "lines" },
);
</script>

<template>
  <section class="box">
    <div v-if="props.head !== undefined" class="box__head">{{ props.head }}</div>
    <dl v-if="props.body === 'lines'" class="box__lines">
      <slot />
    </dl>
    <slot v-else />
    <div v-if="props.foot !== undefined || $slots.foot" class="box__foot">
      <slot name="foot">{{ props.foot }}</slot>
    </div>
  </section>
</template>

<style scoped>
.box {
  min-width: 0;
  padding: 4px 14px 6px;
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  background: var(--bg-2);
  --surface: var(--bg-2);
}

.box__head {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 36px;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
}

.box__lines {
  display: grid;
  grid-template-columns: max-content minmax(0, 1fr);
  align-items: start;
  column-gap: 12px;
  margin: 0;
}

.box__foot {
  margin: 2px 0 6px;
  padding-top: 8px;
  border-top: 1px solid var(--border-1);
  font-size: var(--fs-11);
  line-height: 1.45;
  color: var(--text-faint);
}

.box__foot :deep(a) {
  color: var(--accent-strong);
  font-weight: 600;
  text-decoration: none;
}

.box__foot :deep(a:hover) {
  text-decoration: underline;
}
</style>
