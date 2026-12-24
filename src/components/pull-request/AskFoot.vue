<script setup lang="ts">
import { Check, ExternalLink } from "@lucide/vue";

import PRismButton from "@/components/ui/PRismButton.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useOpenLink } from "@/composables/useOpenLink";

const props = withDefaults(
  defineProps<{
    url: string;
    done?: boolean;
  }>(),
  { done: true },
);

const emit = defineEmits<{ done: [] }>();
const { openLink } = useOpenLink();

function reply(): void {
  void openLink(props.url);
}
</script>

<template>
  <div class="ask-foot">
    <PRismButton size="sm" @click="reply">
      Reply on GitHub
      <ExternalLink class="icon icon--xs" aria-hidden="true" />
    </PRismButton>
    <PRismTooltip v-if="props.done" text="Hides it until someone writes again" :as-child="true">
      <PRismButton variant="ghost" size="sm" @click="emit('done')">
        <Check class="icon icon--xs" aria-hidden="true" />
        Done
      </PRismButton>
    </PRismTooltip>
    <slot />
  </div>
</template>

<style scoped>
.ask-foot {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  align-items: center;
  padding: 8px 12px 8px 43px;
  border-top: 1px solid var(--border-1);
  background: var(--bg-2);
}
</style>
