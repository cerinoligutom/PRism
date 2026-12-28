<script setup lang="ts">
import GuideText from "@/components/guide/GuideText.vue";
import { statIcon } from "@/components/pull-request/paneStatIcons";
import { GUIDE_PANE_STATS } from "@/lib/guide";
import { paneStatsData } from "./data";

const data = paneStatsData();
</script>

<template>
  <dl class="signs">
    <div v-for="stat in data.stats" :key="stat.id">
      <dt>
        <span class="signs__sign">
          <component
            :is="statIcon(stat, data.state)"
            class="signs__stat-icon"
            :class="`tone--${stat.tone}`"
            aria-hidden="true"
          />
        </span>
        {{ stat.label }}
      </dt>
      <dd><GuideText :text="GUIDE_PANE_STATS[stat.id]" /></dd>
    </div>
  </dl>
</template>
