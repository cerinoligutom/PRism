<script setup lang="ts">
import SitePicture from "../ui/SitePicture.vue";
</script>

<template>
  <section class="part wrap beside beside--right">
    <i class="glow passes beside__glow tone--merged" aria-hidden="true" />
    <div class="cut rise">
      <SitePicture
        name="stats"
        alt="The page Stats for 12 months, with how many pull requests were merged and reviewed and how long that took"
      />
    </div>
    <div class="rise">
      <h2 class="part__title">How are you doing?</h2>
      <p class="lead">What you merged and reviewed in the last week, month, quarter or year, how long it took, and how that compares with the time before.</p>
    </div>
  </section>
</template>

<style scoped>
.beside {
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 1fr) 24rem;
  gap: 2.5rem 4.5rem;
  align-items: center;
}

/* Beside the picture, because behind it nobody would see it. */
.beside__glow {
  top: calc(50% - 30rem);
  right: -34vw;
  width: 88vw;
  height: 60rem;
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
