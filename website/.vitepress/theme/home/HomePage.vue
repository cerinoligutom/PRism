<script setup lang="ts">
import GetPrism from "./GetPrism.vue";
import HeroSection from "./HeroSection.vue";
import KeepsLooking from "./KeepsLooking.vue";
import LiveWindow from "./LiveWindow.vue";
import OnlyReads from "./OnlyReads.vue";
import PairSection from "./PairSection.vue";
import SortedSections from "./SortedSections.vue";
import StatsSection from "./StatsSection.vue";
</script>

<template>
  <main id="content" class="home">
    <HeroSection />
    <LiveWindow />
    <SortedSections />
    <PairSection />
    <KeepsLooking />
    <StatsSection />
    <OnlyReads />
    <GetPrism />
  </main>
</template>

<style scoped>
/* Lights reach past the window's edge. */
.home {
  overflow-x: clip;
}
</style>
