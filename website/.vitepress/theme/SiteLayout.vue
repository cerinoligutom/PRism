<script setup lang="ts">
import { computed, ref } from "vue";
import { useData, useRouter } from "vitepress";
import HomePage from "./home/HomePage.vue";
import DocsFrame from "./shell/DocsFrame.vue";
import DocsHeader from "./shell/DocsHeader.vue";
import HomeHeader from "./shell/HomeHeader.vue";
import NotFoundPage from "./shell/NotFoundPage.vue";
import PlainPage from "./shell/PlainPage.vue";
import SiteFooter from "./shell/SiteFooter.vue";
import SiteSearch from "./shell/SiteSearch.vue";
import { usePageTransition } from "./shell/usePageTransition";

const { page, frontmatter } = useData();
const router = useRouter();
usePageTransition(router);
const search = ref<InstanceType<typeof SiteSearch> | null>(null);

const currentPart = computed<"docs" | "whats-new" | undefined>(() => {
  if (page.value.isNotFound) return undefined;
  if (page.value.relativePath === "whats-new.md") return "whats-new";
  if (page.value.relativePath.startsWith("docs/")) return "docs";
  return undefined;
});

function openSearch(): void {
  search.value?.open();
}
</script>

<template>
  <a class="skip" href="#content">Skip to the content</a>
  <template v-if="page.isNotFound">
    <DocsHeader @search="openSearch" />
    <NotFoundPage @search="openSearch" />
    <SiteFooter />
  </template>
  <template v-else-if="frontmatter.layout === 'home'">
    <HomeHeader />
    <HomePage />
    <SiteFooter />
  </template>
  <template v-else-if="frontmatter.layout === 'page'">
    <DocsHeader :current="currentPart" @search="openSearch" />
    <PlainPage />
    <SiteFooter />
  </template>
  <template v-else>
    <DocsHeader current="docs" @search="openSearch" />
    <DocsFrame />
    <SiteFooter />
  </template>
  <SiteSearch ref="search" />
</template>
