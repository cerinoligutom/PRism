<script setup lang="ts">
import GuideText from "@/components/guide/GuideText.vue";
import { WORK_STAT_ICONS } from "@/components/stats/workStatIcons";
import { workStatSigns } from "./data";

const rows = workStatSigns();
</script>

<template>
  <dl class="signs">
    <div v-for="row in rows" :key="row.id">
      <dt>
        <span class="signs__sign">
          <component
            :is="WORK_STAT_ICONS[row.id]"
            class="signs__stat-icon"
            :class="`tone--${row.tone}`"
            aria-hidden="true"
          />
        </span>
        {{ row.label }}
      </dt>
      <dd><GuideText :text="row.text" /></dd>
    </div>
  </dl>
</template>
