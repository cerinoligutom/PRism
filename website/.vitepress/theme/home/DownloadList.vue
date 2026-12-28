<script setup lang="ts">
import { withBase } from "vitepress";
import DownloadFiles, { type System } from "../ui/DownloadFiles.vue";

interface SystemInfo {
  readonly system: System;
  readonly title: string;
  readonly requirement: string;
  readonly more?: { readonly label: string; readonly href: string };
}

const SYSTEMS: readonly SystemInfo[] = [
  {
    system: "macos",
    title: "macOS",
    requirement: "13.3 or later. Signed, and checked by Apple.",
  },
  {
    system: "windows",
    title: "Windows",
    requirement: "10 or later.",
    more: { label: "Why Windows warns you", href: withBase("/docs/install#windows") },
  },
  {
    system: "linux",
    title: "Linux",
    requirement: "Ubuntu 24.04, Debian 13, Fedora 40 or later.",
  },
];
</script>

<template>
  <div class="get">
    <div v-for="{ system, title, requirement, more } in SYSTEMS" :key="system" class="get__system">
      <h3 class="get__title">{{ title }}</h3>
      <p class="get__requirement">
        {{ requirement }}
        <a v-if="more" class="get__more" :href="more.href">{{ more.label }}</a>
      </p>
      <DownloadFiles class="get__files" :system="system" />
    </div>
  </div>
</template>

<style scoped>
.get {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  margin-top: 2rem;
  border-top: 1px solid var(--border-2);
}

.get__system {
  padding: 1.75rem 2rem 0 0;
}

.get__system + .get__system {
  padding-left: 2rem;
  border-left: 1px solid var(--border-1);
}

.get__title {
  font-size: 1.5rem;
  letter-spacing: -0.02em;
  font-weight: 700;
  line-height: 1.55;
}

.get__requirement {
  margin-top: 0.2rem;
  color: var(--text-faint);
  font-size: 0.9375rem;
}

.get__more {
  text-underline-offset: 0.2em;
}

.get__files {
  display: grid;
  gap: 0.3rem;
  margin-top: 1.25rem;
}

@media (max-width: 62rem) {
  .get {
    grid-template-columns: minmax(0, 1fr);
  }

  .get__system,
  .get__system + .get__system {
    padding: 1.5rem 0;
    border-left: 0;
  }

  .get__system + .get__system {
    border-top: 1px solid var(--border-1);
  }
}
</style>
