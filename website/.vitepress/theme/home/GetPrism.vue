<script setup lang="ts">
import { withBase } from "vitepress";
import { data as release } from "../../data/release.data";
import DownloadList from "./DownloadList.vue";
import PrismGlow from "./PrismGlow.vue";

const LINKS = [
  { label: "Install and sign in", href: withBase("/docs/install") },
  { label: "Read a row", href: withBase("/docs/read-a-row") },
  { label: "All keys", href: withBase("/docs/keyboard") },
  { label: "Questions", href: withBase("/docs/questions") },
] as const;
</script>

<template>
  <section id="get" class="part wrap get-prism">
    <PrismGlow class="get-prism__glow" />
    <h2 class="part__title">Get PRism</h2>
    <p class="version">Version {{ release.version }}</p>
    <p v-if="release.prerelease" class="version__note">It's an alpha: it works, and some things will still change.</p>
    <DownloadList class="rise" />
    <p class="next">
      <span>New to PRism?</span>
      <a v-for="link in LINKS" :key="link.href" class="link" :href="link.href">{{ link.label }}</a>
    </p>
  </section>
</template>

<style scoped>
.get-prism {
  position: relative;
}

/* The page ends here, so it stays. */
.get-prism__glow {
  --passes: glow-comes;
  --while: entry 25% entry 100%;
  bottom: -14.5rem;
  height: 40rem;
}

@media (max-width: 40rem) {
  .get-prism__glow {
    bottom: -11rem;
    height: 30rem;
  }
}

.version {
  margin-top: 0.7rem;
  font-size: 0.9375rem;
  color: var(--text-faint);
}

.version__note {
  font-size: 0.9375rem;
  color: var(--text-faint);
}

.next {
  margin-top: 3.5rem;
  padding-top: 1.5rem;
  border-top: 1px solid var(--border-1);
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem 2.5rem;
  font-size: 1rem;
  color: var(--text-mute);
}
</style>
