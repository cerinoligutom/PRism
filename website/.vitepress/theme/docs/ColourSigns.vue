<script setup lang="ts">
import GuideText from "@/components/guide/GuideText.vue";
import { colourSigns } from "./data";

const rows = colourSigns();
</script>

<template>
  <dl class="signs signs--colours">
    <div v-for="row in rows" :key="row.tone" :class="`tone--${row.tone}`">
      <dt>
        <span class="signs__swatch" aria-hidden="true" />
        {{ row.name }}
      </dt>
      <dd><GuideText :text="row.text" /></dd>
    </div>
  </dl>
</template>
