<script setup lang="ts">
import GuideText from "@/components/guide/GuideText.vue";
import SitePicture from "../ui/SitePicture.vue";
import { GUIDE_FIGURE_ALT, rowParts } from "./data";

const parts = rowParts();
</script>

<template>
  <!-- On a phone the picture is wider than the page, and scrolls with the arrow keys too. -->
  <figure class="doc__figure" tabindex="0">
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
