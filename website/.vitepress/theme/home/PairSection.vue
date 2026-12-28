<script setup lang="ts">
import SitePicture from "../ui/SitePicture.vue";
</script>

<template>
  <section class="part wrap pair">
    <div>
      <h2 class="pair__title">Open it, and you're at the line</h2>
      <p class="pair__lead">The threads that wait for you come first, in full and with the code they're about. You answer on GitHub, one click away.</p>
      <div class="cut pair__cut">
        <SitePicture
          name="thread"
          alt="A review thread in worker.rs line 142, with the changed code, three comments and the buttons Reply on GitHub and Done"
        />
      </div>
    </div>
    <div>
      <h2 class="pair__title">And you see how it's going</h2>
      <p class="pair__lead">Threads, reviewers and checks at a glance. Then how long it's been open, how long the first review took, and how fast answers come.</p>
      <div class="cut pair__cut">
        <SitePicture
          name="signals"
          alt="The top of a pull request with its threads, reviewers, checks and eight stats"
        />
      </div>
    </div>
  </section>
</template>

<style scoped>
.part {
  margin-top: clamp(5.5rem, 9.5vw, 8.75rem);
}

.pair {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 3rem 4rem;
}

.pair__title {
  font-size: clamp(1.75rem, 1.1rem + 1.6vw, 2.5rem);
  line-height: 1.04;
  letter-spacing: -0.032em;
  font-weight: 640;
}

.pair__lead {
  color: var(--text-mute);
  font-size: 1.0625rem;
  margin-top: 1.1rem;
  max-width: 34em;
  min-height: 5.2em;
}

.pair__cut {
  margin-top: 1.75rem;
}

@media (max-width: 62rem) {
  .pair {
    grid-template-columns: minmax(0, 1fr);
  }

  .pair__lead {
    min-height: 0;
  }
}
</style>
