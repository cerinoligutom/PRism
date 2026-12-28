<script setup lang="ts">
import { computed } from "vue";

import GuideText from "@/components/guide/GuideText.vue";
import AskMark from "@/components/ui/AskMark.vue";
import { askSigns, type AskBoxId } from "./data";

const props = defineProps<{ group: AskBoxId }>();
const box = computed(() => askSigns(props.group));
</script>

<template>
  <div class="signs-group">
    <dl class="signs">
      <div v-for="row in box.rows" :key="row.kind">
        <dt>
          <span class="signs__sign"><AskMark :kind="row.kind" look="new" /></span>
          <span class="signs__sign signs__sign--seen">
            <AskMark :kind="row.kind" look="seen" />
          </span>
          {{ row.short }}
        </dt>
        <dd><GuideText :text="row.text" /></dd>
      </div>
    </dl>
    <p class="signs__foot">{{ box.foot }}</p>
  </div>
</template>
