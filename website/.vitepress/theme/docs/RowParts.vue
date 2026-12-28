<script setup lang="ts">
import GuideText from "@/components/guide/GuideText.vue";
import SitePicture from "../ui/SitePicture.vue";
import { GUIDE_FIGURE_ALT, rowParts } from "./data";

const parts = rowParts();
</script>

<template>
  <figure class="doc__figure">
    <SitePicture name="guide-figure" :alt="GUIDE_FIGURE_ALT" />
  </figure>
  <ol class="parts">
    <li v-for="part in parts" :key="part.id">
      <i aria-hidden="true">{{ part.number }}</i>
      <div>
        <b>{{ part.name }}</b>
        <p><GuideText :text="part.text" /></p>
      </div>
    </li>
  </ol>
</template>
