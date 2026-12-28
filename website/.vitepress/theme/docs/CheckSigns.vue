<script setup lang="ts">
import GuideText from "@/components/guide/GuideText.vue";
import PRismCheckSign from "@/components/ui/PRismCheckSign.vue";
import { checkSigns } from "./data";

const rows = checkSigns();
</script>

<template>
  <dl class="signs">
    <div v-for="row in rows" :key="row.state">
      <dt>
        <span class="signs__sign">
          <PRismCheckSign :state="row.state" :done="row.done" :total="row.total" />
        </span>
        {{ row.short }}
      </dt>
      <dd><GuideText :text="row.text" /></dd>
    </div>
  </dl>
</template>
