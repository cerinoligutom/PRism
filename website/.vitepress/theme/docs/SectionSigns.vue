<script setup lang="ts">
import { computed } from "vue";

import GuideText from "@/components/guide/GuideText.vue";
import SectionIcon from "@/components/ui/SectionIcon.vue";
import { sectionSigns, type SectionSignGroup } from "./data";

const props = defineProps<{ group: SectionSignGroup }>();
const rows = computed(() => sectionSigns(props.group));
</script>

<template>
  <dl class="signs">
    <div v-for="row in rows" :key="row.section">
      <dt>
        <span class="signs__sign"><SectionIcon :section="row.section" /></span>
        {{ row.name }}
      </dt>
      <dd><GuideText :text="row.explanation" /></dd>
    </div>
  </dl>
</template>
