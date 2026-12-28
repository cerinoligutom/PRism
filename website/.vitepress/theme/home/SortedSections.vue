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
    <div class="wrap rise">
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
        <i class="glow passes rays__glow" aria-hidden="true" />
        <div class="wrap rays__in">
          <div>
            <div class="rays__name">
              <i class="tile rays__tile" aria-hidden="true">
                <SectionIcon :section="item.section" />
              </i>
              <h3 class="rays__title rise">{{ SECTION_INFO[item.section].name }}</h3>
            </div>
            <p class="rays__text rise">{{ item.text }}</p>
          </div>
          <div class="cut cut--row rise">
            <SitePicture :name="item.shot" :alt="item.alt" />
          </div>
        </div>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.rays {
  margin-top: 3.5rem;
}

.rays__item {
  view-timeline: --row;
  position: relative;
  padding-block: 2.6rem;
}

.rays__item + .rays__item {
  border-top: 1px solid var(--border-1);
}

.rays__glow {
  top: calc(50% - 26rem);
  left: -34vw;
  width: 88vw;
  height: 48rem;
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
  background: linear-gradient(var(--tone), var(--tone)) no-repeat color-mix(in oklab, var(--tone) 18%, var(--bg-1));
}

.rays__tile {
  position: relative;
}

/* Beside its icon, which stays where it is. */
.rays__title {
  --from: 0rem;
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

/* The light comes in from the left while the row comes up, and fills the icon. */
@media screen and (prefers-reduced-motion: no-preference) {
  @supports ((animation-timeline: view()) and (animation-range: entry)) {
    .rays__name::before {
      animation: ray-fills linear both;
      animation-timeline: --row;
      animation-range: cover 12% cover 34%;
    }

    .rays__tile,
    .rays__tile :deep(svg) {
      animation: ray-arrives linear both;
      animation-timeline: --row;
      animation-range: cover 31% cover 37%;
    }

    .rays__tile :deep(svg) {
      animation-name: ray-arrives-sign;
    }
  }
}

@keyframes ray-fills {
  from {
    background-size: 0 100%;
  }
  to {
    background-size: 100% 100%;
  }
}

@keyframes ray-arrives {
  from {
    background: color-mix(in oklab, var(--tone) 18%, var(--bg-1));
  }
}

@keyframes ray-arrives-sign {
  from {
    color: var(--tone);
  }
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
