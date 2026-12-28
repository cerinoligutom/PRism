<script setup lang="ts">
import SectionIcon from "@/components/ui/SectionIcon.vue";
import type { Section } from "@/api/types";
import { SECTION_INFO } from "@/lib/sections";
import { PHONE_PRISM, WIDE_PRISM } from "./prism";

const INCOMING = [
  { span: "ada opened acme/dashboard #101", text: "chi commented on acme/api #1195" },
  { span: "renovate updated acme/mobile #352", text: "CI failed on acme/api #1188" },
  { span: "chi closed acme/infra #81", text: "dana-k pushed 3 commits to acme/web #471" },
  { span: "farah-h commented on acme/web #477", text: "dependabot opened acme/web #490" },
  { span: "CI passed on acme/docs #213", text: "ben-okafor commented on acme/web #482" },
  { span: "ada pushed to main", text: "emeka requested your review on acme/api #1204" },
  { span: "chi resolved a conversation", text: "github-actions commented on acme/docs #213" },
  { span: "dana-k merged acme/api #1187", text: "ada approved acme/dashboard #101" },
  { span: "CI is running on acme/dashboard #97", text: "farah-h reviewed acme/api #1188" },
  { span: "emeka edited acme/web #472", text: "chi mentioned you on acme/web #482" },
  {
    span: "ben-okafor labelled acme/api #1199",
    text: "acme/api #1190 was added to the merge queue",
  },
] as const;

interface OutputItem {
  readonly section: Section;
  readonly before: string;
  readonly code?: string;
  readonly after?: string;
}

const OUTPUT: readonly OutputItem[] = [
  {
    section: "needs_action",
    before: "2 checks failed on acme/api #1188, 38 minutes ago",
  },
  { section: "merging", before: "acme/api #1190 is second in the merge queue" },
  {
    section: "ready_to_merge",
    before: "Approved by ada and ben-okafor, 20 minutes ago",
  },
  {
    section: "needs_review",
    before: "emeka asked you 5 hours ago, on acme/api #1204",
  },
  {
    section: "needs_reply",
    before: "ben-okafor in ",
    code: "worker.rs:142",
    after: ", 4 hours ago",
  },
];
</script>

<template>
  <div id="split" class="wrap split">
    <ul class="split__in" aria-label="What GitHub sends you">
      <li v-for="(line, i) in INCOMING" :key="i">
        <span>{{ line.span }}</span>{{ line.text }}
      </li>
    </ul>

    <svg class="split__wide" :viewBox="WIDE_PRISM.viewBox" aria-hidden="true">
      <path v-for="(d, i) in WIDE_PRISM.wires" :key="`wire-${i}`" class="wire" :d="d" />
      <path
        :d="WIDE_PRISM.beam"
        stroke="currentColor"
        :stroke-width="WIDE_PRISM.beamWidth"
        stroke-linecap="round"
        opacity=".6"
      />
      <template v-for="(ray, i) in WIDE_PRISM.rays" :key="`ray-${i}`">
        <path
          :d="ray.faint"
          :style="{ stroke: ray.colour }"
          stroke-width="1.6"
          opacity=".38"
          fill="none"
        />
        <path :id="`ray${i}`" class="ray" :d="ray.line" :style="{ stroke: ray.colour }" />
        <path
          class="pulse"
          :d="ray.line"
          :style="{ '--ray': ray.colour, animationDelay: ray.delay }"
        />
      </template>
      <path
        :d="WIDE_PRISM.prism"
        fill="none"
        stroke="var(--text-strong)"
        :stroke-width="WIDE_PRISM.prismWidth"
        stroke-linejoin="round"
      />
    </svg>

    <svg
      class="split__phone phone-only"
      :viewBox="PHONE_PRISM.viewBox"
      preserveAspectRatio="xMinYMid meet"
      aria-hidden="true"
    >
      <path v-for="(d, i) in PHONE_PRISM.wires" :key="`phone-wire-${i}`" class="wire" :d="d" />
      <path
        :d="PHONE_PRISM.beam"
        stroke="currentColor"
        :stroke-width="PHONE_PRISM.beamWidth"
        stroke-linecap="round"
        opacity=".6"
      />
      <path
        v-for="(ray, i) in PHONE_PRISM.rays"
        :key="`phone-ray-${i}`"
        class="ray"
        :d="ray.line"
        :style="{ stroke: ray.colour }"
      />
      <path
        :d="PHONE_PRISM.prism"
        fill="none"
        stroke="var(--text-strong)"
        :stroke-width="PHONE_PRISM.prismWidth"
        stroke-linejoin="round"
      />
    </svg>

    <ul class="split__out">
      <li
        v-for="item in OUTPUT"
        :key="item.section"
        class="split__row"
        :class="`tone--${SECTION_INFO[item.section].tone}`"
      >
        <i class="tile" aria-hidden="true"><SectionIcon :section="item.section" /></i>
        <div>
          <b>{{ SECTION_INFO[item.section].name }}</b>
          <span>{{ item.before }}<code v-if="item.code">{{ item.code }}</code>{{ item.after }}</span>
        </div>
      </li>
    </ul>
  </div>
</template>

<style scoped>
.split {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 37.5rem 23.5rem;
  height: 24.75rem;
  margin-top: 2.75rem;
}

.split__in {
  justify-self: end;
  width: 100vw;
  display: grid;
  grid-auto-rows: 2.25rem;
  align-items: center;
  justify-items: end;
  white-space: nowrap;
  font-size: 0.875rem;
  color: color-mix(in oklab, var(--text-faint) 88%, var(--bg-1));
  padding-right: 0.9rem;
  mask-image: linear-gradient(90deg, transparent calc(100% - 28rem), #000 calc(100% - 9rem));
}

.split__in span {
  margin-right: 2.25em;
}

.split__wide,
.split__phone {
  width: 100%;
  height: 100%;
  overflow: visible;
}

.split__out {
  display: grid;
  grid-template-rows: repeat(5, 4.75rem);
  padding-block: 0.5rem;
}

.split__row {
  display: grid;
  grid-template-columns: 2rem minmax(0, 1fr);
  gap: 0 0.9rem;
  align-items: center;
}

.split__row b {
  display: block;
  font-weight: 620;
  font-size: 1.125rem;
  line-height: 1.3;
  color: var(--text-strong);
}

.split__row span {
  display: block;
  font-size: 0.875rem;
  line-height: 1.4;
  color: var(--text-faint);
}

.split__row code {
  color: var(--text);
  font-size: 0.8125rem;
}

.wire {
  fill: none;
  stroke: var(--border-2);
  stroke-width: 1.25;
}

.ray {
  stroke-width: 4;
  stroke-linecap: round;
  fill: none;
}

/* On the light page, a white spark would look like a gap in the beam. */
.pulse {
  fill: none;
  stroke: color-mix(in oklab, var(--ray) 50%, white);
  stroke-width: 4;
  stroke-linecap: round;
  stroke-dasharray: 26 1200;
  stroke-dashoffset: 26;
  opacity: 0;
}

@media (prefers-color-scheme: dark) {
  .pulse {
    stroke: color-mix(in oklab, var(--ray) 25%, white);
  }
}

@media (prefers-reduced-motion: no-preference) {
  .pulse {
    animation: prism-run 6s linear infinite;
  }

  @keyframes prism-run {
    0% {
      stroke-dashoffset: 26;
      opacity: 0;
    }
    4% {
      opacity: 1;
    }
    24% {
      opacity: 1;
    }
    30%,
    100% {
      stroke-dashoffset: -520;
      opacity: 0;
    }
  }
}

.phone-only {
  display: none;
}

@media (max-width: 62rem) {
  .split {
    grid-template-columns: minmax(0, 1fr);
    height: auto;
    margin-top: 2.5rem;
  }

  .split__in,
  .split__wide {
    display: none;
  }

  .phone-only {
    display: block;
  }

  .split__phone {
    height: 15rem;
  }

  .split__out {
    grid-template-rows: none;
    grid-auto-rows: auto;
    gap: 1.35rem;
  }
}
</style>
