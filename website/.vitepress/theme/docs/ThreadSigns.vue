<script setup lang="ts">
import GuideText from "@/components/guide/GuideText.vue";
import PRismMeter from "@/components/ui/PRismMeter.vue";
import type { Part } from "@/lib/signals";
import { threadSigns, type ThreadSignKind } from "./data";

const rows = threadSigns();

function threadParts(kind: ThreadSignKind): readonly Part[] {
  return [{ kind, count: 1 }];
}
</script>

<template>
  <dl class="signs">
    <div v-for="row in rows" :key="row.kind">
      <dt>
        <span class="signs__sign">
          <PRismMeter class="signs__meter" :parts="threadParts(row.kind)" />
        </span>
        {{ row.short }}
      </dt>
      <dd><GuideText :text="row.text" /></dd>
    </div>
  </dl>
</template>
