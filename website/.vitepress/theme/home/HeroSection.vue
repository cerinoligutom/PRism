<script setup lang="ts">
import PrismSplit from "./PrismSplit.vue";
</script>

<template>
  <section class="hero">
    <div class="wrap hero__head">
      <h1 class="hero__title"><span class="hero__line">See where</span> <span class="hero__line">you're needed.</span></h1>
      <div class="hero__say">
        <p class="hero__text">PRism is a desktop app that collects every GitHub pull request you're part of, and sorts them by what they want from you: who's waiting, in which file and line, and since when.</p>
        <div class="hero__go">
          <a class="button" href="#get">
            <span class="os os--macos">Download for macOS</span>
            <span class="os os--windows">Download for Windows</span>
            <span class="os os--linux">Download for Linux</span>
            <span class="os os--other">Download</span>
          </a>
          <a class="link hero__more needs-js" href="#live">Try it on this page</a>
        </div>
        <p class="hero__fine">
          <span class="os os--macos">Free and open source. Also for Windows and Linux.</span>
          <span class="os os--windows">Free and open source. Also for macOS and Linux.</span>
          <span class="os os--linux">Free and open source. Also for macOS and Windows.</span>
          <span class="os os--other">Free and open source, for macOS, Windows and Linux.</span>
        </p>
      </div>
    </div>
    <PrismSplit />
  </section>
</template>

<style scoped>
.hero {
  padding-top: clamp(2.5rem, 5vw, 5rem);
}

.hero__head {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 25.5rem;
  gap: 2rem 4rem;
  align-items: end;
}

.hero__title {
  /* The last part keeps "needed." in one piece with much larger text on a phone. */
  font-size: min(clamp(2.9rem, 1rem + 6vw, 6.5rem), 21vw);
  line-height: 0.94;
  letter-spacing: -0.04em;
  font-weight: 640;
  margin-left: -0.045em;
}

.hero__line {
  display: block;
}

.hero__text {
  color: var(--text-mute);
  font-size: 1.125rem;
}

.hero__go {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 1rem 1.5rem;
  margin-top: 1.5rem;
}

.hero__fine {
  font-size: 0.875rem;
  color: var(--text-faint);
  margin-top: 1rem;
}

@media screen and (prefers-reduced-motion: no-preference) {
  .hero__line,
  .hero__say > * {
    animation: hero-in var(--arrive) var(--settle) backwards;
  }

  .hero__line + .hero__line {
    animation-delay: 0.06s;
  }

  .hero__say > * {
    animation-delay: 0.12s;
  }

  .hero__say > * + * {
    animation-delay: 0.18s;
  }

  .hero__say > * + * + * {
    animation-delay: 0.24s;
  }
}

/* Not from 0: Chrome would only count the title as shown once the animation is over. */
@keyframes hero-in {
  from {
    opacity: 0.01;
    translate: 0 1rem;
  }
}

@media (max-width: 74rem) {
  .hero__head {
    grid-template-columns: minmax(0, 1fr);
    align-items: start;
  }

  .hero__say {
    max-width: 36rem;
  }
}

/* The app further down is only there on a wider window, whatever the text size: see LiveWindow.vue. */
@media (max-width: 992px) {
  .hero__more {
    display: none;
  }
}
</style>
