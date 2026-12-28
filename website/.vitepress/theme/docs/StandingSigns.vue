<script setup lang="ts">
import GuideText from "@/components/guide/GuideText.vue";
import PRismStanding from "@/components/ui/PRismStanding.vue";
import { DOCS_NOW, standingSigns } from "./data";

const rows = standingSigns();
</script>

<template>
  <dl class="signs signs--labels">
    <div v-for="row in rows" :key="row.kind">
      <dt>
        <span class="signs__sign"><PRismStanding :standing="row.standing" :now="DOCS_NOW" /></span>
      </dt>
      <dd><GuideText :text="row.text" /></dd>
    </div>
  </dl>
</template>
