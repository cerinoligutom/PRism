<script setup lang="ts">
import { Check } from "@lucide/vue";
import SitePicture from "../ui/SitePicture.vue";

const FACTS = [
  "Notifications say who wants what, and where.",
  "Next to the clock on Windows, in the top bar or panel on Linux.",
  "You choose what's worth a notification.",
] as const;
</script>

<template>
  <section class="part band">
    <div class="wrap beside">
      <div class="rise">
        <h2 class="part__title">Close the window. It keeps looking.</h2>
        <p class="lead">The icon in the menu bar shows how many pull requests have something new, and its menu opens each one at the place it's about.</p>
        <ul class="facts">
          <li v-for="fact in FACTS" :key="fact">
            <Check class="i" aria-hidden="true" />{{ fact }}
          </li>
        </ul>
      </div>
      <div class="photo rise">
        <SitePicture
          name="menu"
          alt="The menu of PRism's icon in the menu bar of macOS, with new pull requests on top and a line for each section"
        />
      </div>
    </div>
  </section>
</template>

<style scoped>
.band {
  background: var(--bg-2);
  padding-block: clamp(4rem, 7vw, 6.5rem);
}

.beside {
  display: grid;
  grid-template-columns: 25rem minmax(0, 1fr);
  gap: 2.5rem 4.5rem;
  align-items: center;
}

.photo {
  border-radius: 14px;
  overflow: hidden;
}

.facts {
  margin-top: 1.75rem;
  display: grid;
  gap: 0.85rem;
  font-size: 1rem;
  color: var(--text-mute);
}

.facts li {
  padding-left: 1.6rem;
  position: relative;
}

.facts .i {
  position: absolute;
  left: 0;
  top: 0.28em;
  color: var(--success);
  stroke-width: 2.6;
}

/* It opens to the edges of the window while it comes up. */
@media screen and (prefers-reduced-motion: no-preference) {
  @supports ((animation-timeline: view()) and (animation-range: entry)) {
    .band {
      animation: band-opens ease-out both;
      animation-timeline: view();
      animation-range: entry 5% entry 75%;
    }
  }
}

@keyframes band-opens {
  from {
    clip-path: inset(0 var(--edge) round 1.75rem);
  }
  to {
    clip-path: inset(0 0 round 0);
  }
}

@media (max-width: 62rem) {
  .beside {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
