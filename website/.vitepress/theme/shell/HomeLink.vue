<script setup lang="ts">
import { withBase } from "vitepress";
import PRismLogo from "@/components/ui/PRismLogo.vue";
</script>

<template>
  <a class="home-link" :href="withBase('/')"><PRismLogo class="home-link__logo" />PRism</a>
</template>

<style scoped>
.home-link {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--text-strong);
  text-decoration: none;
}

.home-link__logo {
  flex: none;
  width: 1.75rem;
  height: 1.75rem;
}
</style>
