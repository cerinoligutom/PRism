<script setup lang="ts">
import GuideText from "@/components/guide/GuideText.vue";
import PRismState from "@/components/ui/PRismState.vue";
import { stateSigns } from "./data";

const rows = stateSigns();
</script>

<template>
  <dl class="signs">
    <div v-for="row in rows" :key="row.kind">
      <dt>
        <span class="signs__sign"><PRismState :kind="row.kind" aria-hidden="true" /></span>
        {{ row.short }}
      </dt>
      <dd><GuideText :text="row.text" /></dd>
    </div>
  </dl>
</template>
