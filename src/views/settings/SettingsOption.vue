<script setup lang="ts">
import type { Component } from "vue";

interface Props {
  name?: string;
  text?: string;
  icon?: Component;
  off?: boolean;
  short?: boolean;
}

withDefaults(defineProps<Props>(), {
  name: "",
  text: "",
});
</script>

<template>
  <div class="option" :class="{ 'option--off': off, 'option--short': short }">
    <component :is="icon" v-if="icon" class="icon" aria-hidden="true" />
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

.option--off .option__name {
  color: var(--text-faint);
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
</style>
