<script setup lang="ts">
import type { Component } from "vue";

interface Props {
  name?: string;
  text?: string;
  icon?: Component;
  short?: boolean;
  part?: boolean;
}

withDefaults(defineProps<Props>(), {
  name: "",
  text: "",
  part: false,
});
</script>

<template>
  <div class="option" :class="{ 'option--short': short, 'option--part': part }">
    <slot v-if="!part" name="start">
      <component :is="icon" v-if="icon" class="icon" aria-hidden="true" />
    </slot>
    <div class="option__main">
      <div class="option__name"><slot name="name">{{ name }}</slot></div>
      <div v-if="text || $slots.text" class="option__text">
        <slot name="text">{{ text }}</slot>
      </div>
    </div>
    <div class="option__control"><slot name="control" /></div>
  </div>
</template>

<style scoped>
.option {
  display: flex;
  align-items: center;
  gap: 12px;
  min-height: 52px;
  padding: 8px 14px;
}

.option + .option {
  border-top: 1px solid var(--border-1);
}

.option > .icon {
  color: var(--text-faint);
}

.option__main {
  flex: 1 1 auto;
  min-width: 0;
}

.option__name {
  font-size: var(--fs-12);
  font-weight: 500;
  color: var(--text-strong);
  display: flex;
  align-items: center;
  gap: 7px;
}

.option__text {
  font-size: var(--fs-11);
  line-height: 1.45;
  color: var(--text-faint);
}

.option__text :deep(code) {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text);
}

.option__control {
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.option--short {
  min-height: 40px;
  padding-block: 5px;
}

.option--part {
  padding-left: calc(14px + 16px + 12px);
}
</style>
