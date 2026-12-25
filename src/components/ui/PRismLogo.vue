<script setup lang="ts">
import { LOGO } from "@/lib/logo";
</script>

<template>
  <svg
    viewBox="0 0 64 64"
    fill="none"
    :stroke-width="LOGO.lineWidth"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <line v-bind="LOGO.light" stroke="currentColor" opacity="0.55" />
    <line v-for="ray in LOGO.rays" :key="ray.stroke" v-bind="ray" />
    <path :d="LOGO.prism" stroke="currentColor" />
  </svg>
</template>
