<script setup lang="ts">
import SitePicture from "../ui/SitePicture.vue";
</script>

<template>
  <section class="part wrap pair">
    <i class="glow passes pair__glow tone--talk" aria-hidden="true" />
    <i class="glow passes pair__glow pair__glow--second tone--review" aria-hidden="true" />
    <div class="rise">
      <h2 class="pair__title">Open it, and you're at the line</h2>
      <p class="pair__lead">The threads that wait for you come first, in full and with the code they're about. You answer on GitHub, one click away.</p>
      <div class="cut pair__cut">
        <SitePicture
          name="thread"
          alt="A review thread in worker.rs line 142, with the changed code, three comments and the buttons Reply on GitHub and Done"
        />
      </div>
    </div>
    <div class="rise pair__second">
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
.pair {
  position: relative;
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 3rem 4rem;
}

.pair__glow {
  top: 6rem;
  left: -22vw;
  width: 74vw;
  height: 46rem;
}

.pair__glow--second {
  left: auto;
  right: -22vw;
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

@media (width > 62rem) {
  .pair__second {
    --late: 2.5rem;
  }
}

@media (max-width: 62rem) {
  .pair {
    grid-template-columns: minmax(0, 1fr);
  }

  .pair__lead {
    min-height: 0;
  }

  .pair__glow {
    top: 0;
    left: -50vw;
    width: 130vw;
  }

  .pair__glow--second {
    top: auto;
    right: -50vw;
    bottom: -8rem;
    left: auto;
  }
}
</style>
