<script setup lang="ts">
import { data as changes } from "../../data/changes.data";
import { data as release } from "../../data/release.data";
import { shownVersions } from "./changes";

const versions = shownVersions(changes.versions, release);
</script>

<template>
  <div class="changes">
    <section v-for="entry in versions" :key="entry.version">
      <h2>
        {{ entry.heading }}<template v-if="entry.date !== ''">, <time :datetime="entry.date">{{ entry.dateLabel }}</time></template>
      </h2>
      <p v-if="entry.note !== ''">{{ entry.note }}</p>
      <div v-html="entry.html"></div>
    </section>
  </div>
</template>
