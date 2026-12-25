<script setup lang="ts">
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { plainGuideText, type GuideEntry } from "@/lib/guide";

const props = defineProps<{ entry: GuideEntry }>();
</script>

<template>
  <PRismTooltip :text="plainGuideText(props.entry.text)" :as-child="true">
    <div class="legend__item">
      <span class="legend__sign"><slot /></span>
      {{ props.entry.short }}
    </div>
  </PRismTooltip>
</template>

<style scoped>
.legend__item {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 25px;
  white-space: nowrap;
}

.legend__sign {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex: none;
  width: 20px;
}
</style>
