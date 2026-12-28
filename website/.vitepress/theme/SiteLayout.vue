<script setup lang="ts">
import { Content, useData } from "vitepress";
import HomePage from "./home/HomePage.vue";

const { frontmatter } = useData();
</script>

<template>
  <a class="skip" href="#content">Skip to the content</a>
  <HomePage v-if="frontmatter.layout === 'home'" />
  <main v-else id="content" class="wrap"><Content class="doc" /></main>
</template>
