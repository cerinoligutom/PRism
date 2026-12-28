<script setup lang="ts">
import SitePicture from "../ui/SitePicture.vue";
</script>

<template>
  <section class="part wrap beside beside--right">
    <div class="cut">
      <SitePicture
        name="stats"
        alt="The page Stats for 12 months, with how many pull requests were merged and reviewed and how long that took"
      />
    </div>
    <div>
      <h2 class="part__title">How are you doing?</h2>
      <p class="lead">What you merged and reviewed in the last week, month, quarter or year, how long it took, and how that compares with the time before.</p>
    </div>
  </section>
</template>

<style scoped>
.beside {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 24rem;
  gap: 2.5rem 4.5rem;
  align-items: center;
}

@media (max-width: 62rem) {
  .beside {
    grid-template-columns: minmax(0, 1fr);
  }

  .beside .cut {
    order: 2;
  }
}
</style>
