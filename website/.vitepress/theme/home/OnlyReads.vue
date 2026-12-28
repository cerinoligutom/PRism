<script setup lang="ts">
const POINTS = [
  {
    title: "It changes nothing on GitHub",
    text: "You reply, review and merge there. PRism takes you to the right place.",
  },
  {
    title: "It talks to GitHub, and to nobody else",
    text: "There's no server in between, no account with us and no telemetry.",
  },
  {
    title: "Your sign-in stays in the keychain",
    text: "Everything else is in a database on your computer.",
  },
  {
    title: "It's open source",
    text: "MIT licence. Read the code, or build it yourself.",
  },
] as const;
</script>

<template>
  <section class="part wrap only">
    <h2 class="part__title">PRism only reads</h2>
    <dl class="only__list">
      <div v-for="point in POINTS" :key="point.title">
        <dt class="only__term">{{ point.title }}</dt>
        <dd class="only__detail">{{ point.text }}</dd>
      </div>
    </dl>
  </section>
</template>

<style scoped>
.part {
  margin-top: clamp(5.5rem, 9.5vw, 8.75rem);
}

.only {
  display: grid;
  grid-template-columns: 25rem minmax(0, 1fr);
  gap: 2.5rem 4.5rem;
}

.part__title {
  font-size: clamp(2rem, 1.2rem + 2.4vw, 3.25rem);
  line-height: 1.04;
  letter-spacing: -0.032em;
  font-weight: 640;
}

.only__list {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 2.25rem 3rem;
}

.only__term {
  font-weight: 620;
  color: var(--text-strong);
  font-size: 1.125rem;
}

.only__detail {
  color: var(--text-mute);
  font-size: 1rem;
  margin-top: 0.35rem;
}

@media (max-width: 62rem) {
  .only,
  .only__list {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
