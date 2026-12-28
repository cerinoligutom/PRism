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
      <div>
        <h2 class="part__title">Close the window. It keeps looking.</h2>
        <p class="lead">The icon in the menu bar shows how many pull requests have something new, and its menu opens each one at the place it's about.</p>
        <ul class="facts">
          <li v-for="fact in FACTS" :key="fact">
            <Check class="i" aria-hidden="true" />{{ fact }}
          </li>
        </ul>
      </div>
      <div class="photo">
        <SitePicture
          name="menu"
          alt="The menu of PRism's icon in the menu bar of macOS, with new pull requests on top and a line for each section"
        />
      </div>
    </div>
  </section>
</template>

<style scoped>
.part {
  margin-top: clamp(5.5rem, 9.5vw, 8.75rem);
}

.band {
  background: var(--bg-2);
  padding-block: clamp(4rem, 7vw, 6.5rem);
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
  padding: 0;
  list-style: none;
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

@media (max-width: 62rem) {
  .beside {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
