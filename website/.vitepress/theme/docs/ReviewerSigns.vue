<script setup lang="ts">
import GuideText from "@/components/guide/GuideText.vue";
import PRismFace from "@/components/ui/PRismFace.vue";
import { sampleReviewerFace, sampleTeamFace, sampleYouFace } from "@/lib/guideSample";
import { reviewerExtraSigns, reviewerSigns } from "./data";

const rows = reviewerSigns().map((row) => ({
  ...row,
  state: sampleReviewerFace(row.kind),
}));

const extras = reviewerExtraSigns().map((extra) => ({
  ...extra,
  state: extra.id === "ring" ? sampleYouFace() : sampleTeamFace(),
}));
</script>

<template>
  <dl class="signs">
    <div v-for="row in rows" :key="row.kind">
      <dt>
        <span class="signs__sign signs__sign--face"><PRismFace :state="row.state" /></span>
        {{ row.short }}
      </dt>
      <dd><GuideText :text="row.text" /></dd>
    </div>
    <div v-for="extra in extras" :key="extra.id">
      <dt>
        <span class="signs__sign signs__sign--face"><PRismFace :state="extra.state" /></span>
        {{ extra.short }}
      </dt>
      <dd><GuideText :text="extra.text" /></dd>
    </div>
  </dl>
</template>
