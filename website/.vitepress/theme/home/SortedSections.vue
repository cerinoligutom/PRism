<script setup lang="ts">
import SectionIcon from "@/components/ui/SectionIcon.vue";
import type { Section } from "@/api/types";
import { SECTION_INFO } from "@/lib/sections";
import SitePicture from "../ui/SitePicture.vue";

interface RaySection {
  readonly section: Section;
  readonly text: string;
  readonly shot: "row-482" | "row-1204" | "row-1188" | "row-101";
  readonly alt: string;
}

const SECTIONS: readonly RaySection[] = [
  {
    section: "needs_reply",
    text: "Someone is waiting for your answer. You see who, in which file and line, and how it starts. It's gone once you reply, react, or mark it as done.",
    shot: "row-482",
    alt: "A pull request where ben-okafor replied in worker.rs line 142 and chi mentioned you in scheduler.rs line 88",
  },
  {
    section: "needs_review",
    text: "You were asked to review, or to look again after changes. A review you started and never submitted shows up here too.",
    shot: "row-1204",
    alt: "A pull request where emeka asked you to review 5 hours ago",
  },
  {
    section: "needs_action",
    text: "Yours, and something's in the way: requested changes, failed checks, conflicts or a branch rule.",
    shot: "row-1188",
    alt: "A pull request with 2 failed checks and changes requested by farah-h",
  },
  {
    section: "ready_to_merge",
    text: "Yours, and nothing is left but to merge it. What waits for someone else comes further down.",
    shot: "row-101",
    alt: "A pull request approved by ada and ben-okafor",
  },
];
</script>

<template>
  <section class="part">
    <div class="wrap">
      <h2 class="part__title">Sorted by what happens next</h2>
      <p class="lead">Every open pull request is in one place only, and says what it asks of you. A colour means the same everywhere in PRism.</p>
    </div>
    <ul class="rays">
      <li
        v-for="item in SECTIONS"
        :key="item.section"
        class="rays__item"
        :class="`tone--${SECTION_INFO[item.section].tone}`"
      >
        <div class="wrap rays__in">
          <div>
            <div class="rays__name">
              <i class="tile rays__tile" aria-hidden="true">
                <SectionIcon :section="item.section" />
              </i>
              <h3 class="rays__title">{{ SECTION_INFO[item.section].name }}</h3>
            </div>
            <p class="rays__text">{{ item.text }}</p>
          </div>
          <div class="cut cut--row">
            <SitePicture :name="item.shot" :alt="item.alt" />
          </div>
        </div>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.part {
  margin-top: clamp(5.5rem, 9.5vw, 8.75rem);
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

.rays {
  margin-top: 3.5rem;
  padding: 0;
  list-style: none;
}

.rays__item {
  position: relative;
  padding-block: 2.6rem;
}

.rays__item + .rays__item {
  border-top: 1px solid var(--border-1);
}

.rays__in {
  display: grid;
  grid-template-columns: 24rem minmax(0, 1fr);
  gap: 1.5rem 4rem;
  align-items: center;
}

.rays__name {
  display: flex;
  align-items: center;
  gap: 0.9rem;
}

.rays__name::before {
  content: "";
  position: absolute;
  left: 0;
  width: calc((100% - min(100% - 2 * var(--edge), var(--wide))) / 2 + 1rem);
  height: 4px;
  background: var(--tone);
}

.rays__tile {
  position: relative;
}

.rays__title {
  font-size: 1.375rem;
  letter-spacing: -0.015em;
  font-weight: 620;
  line-height: 1.55;
}

.rays__text {
  color: var(--text-mute);
  margin-top: 0.75rem;
  max-width: 24em;
  font-size: 1rem;
}

.tile :deep(svg.section-icon) {
  width: 1em;
  height: 1em;
  stroke-width: 2.4;
  color: var(--tone-on);
}

@media (max-width: 62rem) {
  .rays__in {
    grid-template-columns: minmax(0, 1fr);
  }
}

@media (max-width: 40rem) {
  .rays__item {
    padding-block: 2rem;
  }

  .cut--row {
    margin-right: calc(-1 * var(--edge));
    border-right: 0;
    border-radius: 9px 0 0 9px;
  }

  .cut--row :deep(img) {
    width: 38rem;
    max-width: none;
  }
}
</style>
