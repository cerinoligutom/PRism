<script setup lang="ts">
import { Pause, Play } from "@lucide/vue";
import { onBeforeUnmount, onMounted, ref, useTemplateRef } from "vue";
import SectionIcon from "@/components/ui/SectionIcon.vue";
import type { Section } from "@/api/types";
import { SECTION_INFO } from "@/lib/sections";
import { PHONE_PRISM, RUNS, WIDE_PRISM } from "./prism";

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

/** When the spark of a line or a ray has its turn. Most lines have none, and get -1. */
const turnOfLine = (line: number): number => RUNS.findIndex((run) => run.line === line);
const turnOfRay = (ray: number): number => RUNS.findIndex((run) => run.ray === ray);

const split = useTemplateRef<HTMLElement>("split");
const seen = ref(true);
const stopped = ref(false);
let watcher: IntersectionObserver | undefined;

onMounted(() => {
  if (split.value === null) return;
  watcher = new IntersectionObserver(([entry]) => {
    seen.value = entry?.isIntersecting ?? true;
  });
  watcher.observe(split.value);
});

onBeforeUnmount(() => watcher?.disconnect());
</script>

<template>
  <div id="split" ref="split" class="wrap split" :class="{ 'split--still': !seen, 'split--stopped': stopped }">
    <div class="split__light" aria-hidden="true" />

    <ul class="split__in" aria-label="What GitHub sends you">
      <li
        v-for="(line, i) in INCOMING"
        :key="i"
        :class="{ 'split__line--runs': turnOfLine(i) >= 0 }"
        :style="{ '--i': i, '--turn': turnOfLine(i) }"
      >
        <span>{{ line.span }}</span>{{ line.text }}
      </li>
    </ul>

    <svg class="split__wide" :viewBox="WIDE_PRISM.viewBox" aria-hidden="true">
      <defs>
        <linearGradient
          v-for="(run, k) in WIDE_PRISM.runs"
          :id="`run-${k}`"
          :key="`light-${k}`"
          gradientUnits="userSpaceOnUse"
          :x1="WIDE_PRISM.entry - 4"
          :x2="WIDE_PRISM.entry + 4"
        >
          <stop offset="0" class="run-stop" />
          <stop offset="1" class="run-stop run-stop--tint" :style="{ '--ray': run.colour }" />
        </linearGradient>
      </defs>
      <path
        v-for="(d, i) in WIDE_PRISM.wires"
        :key="`wire-${i}`"
        class="wire"
        pathLength="1"
        :d="d"
        :style="{ '--i': i }"
      />
      <path
        class="beam"
        pathLength="1"
        :d="WIDE_PRISM.beam"
        :stroke-width="WIDE_PRISM.beamWidth"
      />
      <template v-for="(ray, i) in WIDE_PRISM.rays" :key="`ray-${i}`">
        <path class="faint" :d="ray.faint" :style="{ stroke: ray.colour }" />
        <path
          class="ray"
          pathLength="1"
          :d="ray.line"
          :style="{ stroke: ray.colour, '--i': i }"
        />
      </template>
      <template v-for="(run, k) in WIDE_PRISM.runs" :key="`run-${k}`">
        <path
          class="spark spark--tail"
          pathLength="100"
          :d="run.path"
          :style="{ stroke: `url(#run-${k})`, '--turn': k }"
        />
        <path
          class="spark"
          pathLength="100"
          :d="run.path"
          :style="{ stroke: `url(#run-${k})`, '--turn': k }"
        />
      </template>
      <path
        class="outline"
        pathLength="1"
        :d="WIDE_PRISM.prism"
        :stroke-width="WIDE_PRISM.prismWidth"
      />
    </svg>

    <svg
      class="split__phone phone-only"
      :viewBox="PHONE_PRISM.viewBox"
      preserveAspectRatio="xMinYMid meet"
      aria-hidden="true"
    >
      <path
        v-for="(d, i) in PHONE_PRISM.wires"
        :key="`phone-wire-${i}`"
        class="wire"
        pathLength="1"
        :d="d"
        :style="{ '--i': i }"
      />
      <path
        class="beam"
        pathLength="1"
        :d="PHONE_PRISM.beam"
        :stroke-width="PHONE_PRISM.beamWidth"
      />
      <path
        v-for="(ray, i) in PHONE_PRISM.rays"
        :key="`phone-ray-${i}`"
        class="ray"
        pathLength="1"
        :d="ray.line"
        :style="{ stroke: ray.colour, '--i': i }"
      />
      <path
        class="outline"
        pathLength="1"
        :d="PHONE_PRISM.prism"
        :stroke-width="PHONE_PRISM.prismWidth"
      />
    </svg>

    <ul class="split__out">
      <li
        v-for="(item, i) in OUTPUT"
        :key="item.section"
        class="split__row"
        :class="`tone--${SECTION_INFO[item.section].tone}`"
        :style="{ '--i': i, '--turn': turnOfRay(i) }"
      >
        <i class="tile split__tile" aria-hidden="true"><SectionIcon :section="item.section" /></i>
        <div class="split__words">
          <b>{{ SECTION_INFO[item.section].name }}</b>
          <span>{{ item.before }}<code v-if="item.code">{{ item.code }}</code>{{ item.after }}</span>
        </div>
      </li>
    </ul>

    <button
      class="split__stop needs-js"
      type="button"
      :aria-label="stopped ? 'Play the animation' : 'Pause the animation'"
      @click="stopped = !stopped"
    >
      <component :is="stopped ? Play : Pause" class="i split__sign" aria-hidden="true" />
    </button>
  </div>
</template>

<style scoped>
.split {
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 1fr) 37.5rem 23.5rem;
  height: 24.75rem;
  margin-top: 2.75rem;
}

/* The light the prism throws on the page: the same five directions as its rays. */
.split__light {
  position: absolute;
  z-index: -1;
  inset: -24rem calc(50% - 50vw) -24rem calc(100% - 61rem + 262px);
  background: conic-gradient(
    in oklab from 0deg at 0 calc(50% - 1rem),
    transparent 46deg,
    var(--danger) 69deg,
    var(--warning-mark) 79deg,
    var(--success) 92deg,
    var(--info) 104deg,
    var(--accent) 117deg,
    transparent 140deg
  );
  mask-image: radial-gradient(
    circle at 0 calc(50% - 1rem),
    transparent 5rem,
    rgb(0 0 0 / 0.95) 10rem,
    rgb(0 0 0 / 0.62) 18rem,
    rgb(0 0 0 / 0.3) 28rem,
    rgb(0 0 0 / 0.1) 40rem,
    transparent 54rem
  );
  opacity: 0.15;
}

@media (prefers-color-scheme: dark) {
  .split__light {
    opacity: 0.24;
  }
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

.split__tile {
  position: relative;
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

.beam {
  fill: none;
  stroke: currentColor;
  stroke-linecap: round;
  opacity: 0.6;
}

.faint {
  fill: none;
  stroke-width: 1.6;
  opacity: 0.38;
}

.ray {
  stroke-width: 4;
  stroke-linecap: round;
  fill: none;
}

.outline {
  fill: none;
  stroke: var(--text-strong);
  stroke-linejoin: round;
}

/* A spark is white until it's in the prism, then it has the colour of its ray. On the
   light page a white one would look like a gap in the ray, so there it's tinted more. */
.run-stop {
  stop-color: var(--text-strong);
}

.run-stop--tint {
  stop-color: color-mix(in oklab, var(--ray) 50%, white);
}

@media (prefers-color-scheme: dark) {
  .run-stop--tint {
    stop-color: color-mix(in oklab, var(--ray) 25%, white);
  }
}

.spark {
  --dash: 2.6;
  fill: none;
  stroke-width: 3;
  stroke-linecap: round;
  stroke-dasharray: var(--dash) 400;
  opacity: 0;
}

.spark--tail {
  --dash: 9;
  stroke-width: 2;
  --shown: 0.45;
}

.split__stop {
  display: none;
}

@media screen and (prefers-reduced-motion: no-preference) {
  /* ------ Once: the light comes on ------ */
  .split__in li {
    animation: split-in 0.6s var(--settle) calc(0.12s + var(--i) * 0.025s) backwards;
  }

  .wire,
  .beam,
  .ray,
  .outline {
    stroke-dasharray: 1 1;
  }

  .wire {
    animation: split-draw 0.55s ease-out calc(0.25s + var(--i) * 0.02s) backwards;
  }

  .outline {
    animation: split-draw 0.75s ease-in-out 0.1s backwards;
  }

  .beam {
    animation: split-draw 0.2s linear 0.74s backwards;
  }

  .faint {
    animation: split-show 0.3s linear 0.9s backwards;
  }

  .ray {
    animation: split-draw 0.45s var(--settle) calc(0.94s + var(--i) * 0.05s) backwards;
  }

  .split__light {
    animation: split-show 1.4s ease-out 1s backwards;
  }

  .split__tile {
    animation: split-lit 0.5s var(--settle) calc(1.08s + var(--i) * 0.05s) backwards;
  }

  .split__words {
    animation: split-words 0.6s var(--settle) calc(1.12s + var(--i) * 0.05s) backwards;
  }

  /* ------ Then: a line at a time finds its way ------ */
  .split {
    --lap: 11s;
    --first: 2.6s;
    --laps: 0;
  }

  /* Without JavaScript nobody could stop it, so it doesn't start. */
  :root[data-js] .split {
    --laps: infinite;
  }

  .split__in .split__line--runs {
    animation:
      split-in 0.6s var(--settle) calc(0.12s + var(--i) * 0.025s) backwards,
      split-told var(--lap) linear calc(var(--first) + var(--turn) * var(--lap) / 5) var(--laps);
  }

  .spark {
    animation:
      spark-run var(--lap) linear calc(var(--first) + var(--turn) * var(--lap) / 5) var(--laps),
      spark-show var(--lap) linear calc(var(--first) + var(--turn) * var(--lap) / 5) var(--laps);
  }

  .split__tile::after {
    content: "";
    position: absolute;
    z-index: -1;
    inset: 0;
    border-radius: inherit;
    background: var(--tone);
    opacity: 0;
    animation: spark-hits var(--lap) linear calc(var(--first) + var(--turn) * var(--lap) / 5) var(--laps);
  }

  .split--still *,
  .split--stopped * {
    animation-play-state: paused;
  }

  .split--still .split__tile::after,
  .split--stopped .split__tile::after {
    animation-play-state: paused;
  }
}

@keyframes split-in {
  from {
    opacity: 0;
    translate: -0.75rem 0;
  }
}

@keyframes split-draw {
  from {
    stroke-dashoffset: 1;
    opacity: 0;
  }
  1% {
    opacity: 1;
  }
}

@keyframes split-show {
  from {
    opacity: 0;
  }
}

@keyframes split-lit {
  from {
    opacity: 0;
    scale: 0.7;
  }
}

@keyframes split-words {
  from {
    opacity: 0;
    translate: -0.5rem 0;
  }
}

@keyframes split-told {
  0%,
  17%,
  100% {
    color: color-mix(in oklab, var(--text-faint) 88%, var(--bg-1));
  }
  1.5%,
  9% {
    color: var(--text-strong);
  }
}

@keyframes spark-run {
  0% {
    stroke-dashoffset: var(--dash);
    animation-timing-function: cubic-bezier(0.45, 0.05, 0.75, 0.9);
  }
  12%,
  100% {
    stroke-dashoffset: calc(var(--dash) - 103);
  }
}

@keyframes spark-show {
  0%,
  12.2%,
  100% {
    opacity: 0;
  }
  1%,
  11.4% {
    opacity: var(--shown, 1);
  }
}

@keyframes spark-hits {
  0%,
  11.2% {
    opacity: 0;
    scale: 1;
    animation-timing-function: ease-out;
  }
  11.8% {
    opacity: 0.5;
    scale: 1.05;
    animation-timing-function: ease-out;
  }
  20%,
  100% {
    opacity: 0;
    scale: 1.75;
  }
}

@media screen and (width > 62rem) and (prefers-reduced-motion: no-preference) {
  .split__stop {
    position: absolute;
    right: 0;
    bottom: -1.75rem;
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text-faint);
    font-size: 0.8125rem;
    cursor: pointer;
    transition: color var(--quick);
  }

  .split__stop:hover {
    color: var(--text-strong);
  }

  .split__sign {
    fill: currentColor;
    stroke-width: 1;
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

  /* From the prism of the smaller drawing. */
  .split__light {
    inset: -28rem calc(50% - 50vw) auto 7.4rem;
    height: 72rem;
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
