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
.part {
  margin-top: clamp(5.5rem, 9.5vw, 8.75rem);
}

.beside {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 24rem;
  gap: 2.5rem 4.5rem;
  align-items: center;
}

.part__title {
  font-size: clamp(2rem, 1.2rem + 2.4vw, 3.25rem);
  line-height: 1.04;
  letter-spacing: -0.032em;
  font-weight: 640;
}

.lead {
  color: var(--text-mute);
  font-size: 1.125rem;
  margin-top: 1.1rem;
  max-width: 34em;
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
