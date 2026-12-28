<script setup lang="ts">
import { SunMoon } from "@lucide/vue";
import { useId, useTemplateRef } from "vue";
import ThemeChoice from "./ThemeChoice.vue";

const id = useId();
const button = useTemplateRef<HTMLButtonElement>("button");
const menu = useTemplateRef<HTMLElement>("menu");

function close(): void {
  menu.value?.hidePopover();
  button.value?.focus();
}
</script>

<template>
  <button
    ref="button"
    class="theme-switch needs-js"
    type="button"
    aria-label="Theme"
    :popovertarget="id"
  >
    <SunMoon class="i theme-switch__icon" aria-hidden="true" />
  </button>
  <div
    :id="id"
    ref="menu"
    class="theme-switch__menu pop"
    popover
    @keydown.enter.prevent="close"
  >
    <ThemeChoice @pick="close" />
  </div>
</template>

<style scoped>
.theme-switch {
  display: grid;
  place-items: center;
  flex: none;
  width: 2.25rem;
  height: 2.25rem;
  margin-inline: -0.55rem;
  padding: 0;
  border: 0;
  background: none;
  color: var(--text-mute);
  cursor: pointer;
  anchor-name: --theme-switch;
  transition: color var(--quick) var(--settle);
}

.theme-switch:hover,
.theme-switch:has(+ .theme-switch__menu:popover-open) {
  color: var(--text-strong);
}

.theme-switch__icon {
  width: 1.15rem;
  height: 1.15rem;
}

.theme-switch__menu {
  position: fixed;
  inset: auto;
  position-anchor: --theme-switch;
  position-area: bottom span-left;
  width: 10.5rem;
  margin: 0.35rem 0 0;
  padding: 0.35rem;
}

/* A browser that can't hold it at its button opens it at the end of the header. */
@supports not (position-area: bottom) {
  .theme-switch__menu {
    top: calc((var(--header-height) + 2.25rem) / 2);
    right: max(var(--edge), (100% - var(--wide)) / 2);
  }
}
</style>
