<script setup lang="ts">
import { computed } from "vue";
import { UNRELEASED_VERSION } from "@/lib/changelogSections";
import { data as release } from "../../data/release.data";
import { data as changes } from "../../data/changes.data";

interface VersionEntry {
  readonly key: string;
  readonly heading: string;
  readonly date: string;
  readonly dateLabel: string;
  readonly note: string;
  readonly html: string;
}

function releaseNumber(version: string): string {
  const [number = version] = version.split(/[-+]/);
  return number;
}

const versions = computed<VersionEntry[]>(() => {
  const unreleased = changes.versions.find(
    (entry) => entry.version === UNRELEASED_VERSION,
  );
  const entries: VersionEntry[] = [];
  if (release.prerelease && unreleased !== undefined) {
    const number = releaseNumber(release.version);
    entries.push({
      key: UNRELEASED_VERSION,
      heading: `${number}, so far`,
      date: "",
      dateLabel: "",
      note: `${number} isn't finished yet, but you can try the pre-release ${release.version}.`,
      html: unreleased.html,
    });
  }
  for (const entry of changes.versions) {
    if (entry.version === UNRELEASED_VERSION) continue;
    entries.push({
      key: entry.version,
      heading: entry.version,
      date: entry.date,
      dateLabel: entry.dateLabel,
      note: "",
      html: entry.html,
    });
  }
  return entries;
});
</script>

<template>
  <div class="changes">
    <section v-for="entry in versions" :key="entry.key" class="changes__version">
      <h2 class="changes__heading">
        {{ entry.heading }}<template v-if="entry.dateLabel !== ''">, <time :datetime="entry.date">{{ entry.dateLabel }}</time></template>
      </h2>
      <p v-if="entry.note !== ''" class="changes__note">{{ entry.note }}</p>
      <div class="changes__body" v-html="entry.html"></div>
    </section>
  </div>
</template>

<style scoped>
.changes__note {
  margin-top: 0.75rem;
  font-size: 1.0625rem;
  color: var(--text-mute);
  max-width: 40em;
}

.changes__version + .changes__version {
  margin-top: 2rem;
}
</style>
