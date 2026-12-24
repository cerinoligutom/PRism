<script setup lang="ts">
import { computed } from "vue";
import { MessageSquare } from "@lucide/vue";

import type { ThreadCounts } from "@/api/types";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";

const props = withDefaults(
  defineProps<{
    threads: ThreadCounts;
    mini?: boolean;
    /** Tooltips mount only while the row is hovered or focused. */
    active?: boolean;
  }>(),
  { mini: false, active: false },
);

const openCount = computed(() => props.threads.needs_you + props.threads.open);
const total = computed(() => openCount.value + props.threads.resolved);

const label = computed<string>(() => {
  if (total.value === 0) return "No threads";
  const open = `${openCount.value} open`;
  const resolved = `${props.threads.resolved} resolved`;
  return `${open}, ${resolved} threads`;
});

const tooltipText = computed(
  () =>
    `${props.threads.needs_you} need you, ${props.threads.open} open, ${props.threads.resolved} resolved`,
);
</script>

<template>
  <template v-if="props.mini">
    <template v-if="openCount > 0">
      <PRismTooltip v-if="props.active" :text="tooltipText" :as-child="true">
        <span
          class="threads-mini"
          :class="{ 'c-accent': props.threads.needs_you > 0 }"
          role="img"
          :aria-label="label"
        >
          <MessageSquare class="icon icon--xs" aria-hidden="true" />
          <span>{{ openCount }}</span>
        </span>
      </PRismTooltip>
      <span
        v-else
        class="threads-mini"
        :class="{ 'c-accent': props.threads.needs_you > 0 }"
        role="img"
        :aria-label="label"
      >
        <MessageSquare class="icon icon--xs" aria-hidden="true" />
        <span>{{ openCount }}</span>
      </span>
    </template>
  </template>
  <template v-else>
    <template v-if="total === 0">
      <PRismTooltip v-if="props.active" :text="tooltipText" :as-child="true">
        <span class="none" role="img" aria-label="No threads">-</span>
      </PRismTooltip>
      <span v-else class="none" role="img" aria-label="No threads">-</span>
    </template>
    <template v-else>
      <PRismTooltip v-if="props.active" :text="tooltipText" :as-child="true">
        <span class="threads" role="img" :aria-label="label">
          <span class="threads__text">
            <template v-if="openCount > 0">
              <template v-if="props.threads.needs_you > 0">
                <b>{{ openCount }}</b> open
              </template>
              <template v-else>{{ openCount }} open</template>
            </template>
            <template v-else>{{ props.threads.resolved }} resolved</template>
          </span>
          <span class="threads__bar" aria-hidden="true">
            <i
              v-if="props.threads.needs_you > 0"
              class="threads__you"
              :style="{ flex: props.threads.needs_you }"
            />
            <i
              v-if="props.threads.open > 0"
              class="threads__open"
              :style="{ flex: props.threads.open }"
            />
            <i
              v-if="props.threads.resolved > 0"
              class="threads__resolved"
              :style="{ flex: props.threads.resolved }"
            />
          </span>
        </span>
      </PRismTooltip>
      <span v-else class="threads" role="img" :aria-label="label">
        <span class="threads__text">
          <template v-if="openCount > 0">
            <template v-if="props.threads.needs_you > 0">
              <b>{{ openCount }}</b> open
            </template>
            <template v-else>{{ openCount }} open</template>
          </template>
          <template v-else>{{ props.threads.resolved }} resolved</template>
        </span>
        <span class="threads__bar" aria-hidden="true">
          <i
            v-if="props.threads.needs_you > 0"
            class="threads__you"
            :style="{ flex: props.threads.needs_you }"
          />
          <i
            v-if="props.threads.open > 0"
            class="threads__open"
            :style="{ flex: props.threads.open }"
          />
          <i
            v-if="props.threads.resolved > 0"
            class="threads__resolved"
            :style="{ flex: props.threads.resolved }"
          />
        </span>
      </span>
    </template>
  </template>
</template>

<style scoped>
.threads {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.threads__bar {
  display: flex;
  gap: 2px;
  height: 4px;
  border-radius: 2px;
  overflow: hidden;
  background: var(--bg-4);
}

.threads__bar i {
  display: block;
}

.threads__you {
  background: var(--accent);
}

.threads__open {
  background: var(--info);
}

.threads__resolved {
  background: var(--success);
  opacity: 0.75;
}

.threads__text {
  font-size: var(--fs-11);
  white-space: nowrap;
  line-height: 1.3;
}

.threads__text b {
  color: var(--accent-strong);
  font-weight: 600;
}

.none {
  color: var(--text-disabled);
}

.threads-mini {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  color: var(--text-mute);
}

.c-accent {
  color: var(--accent-strong);
}

:root[data-density="compact"] .threads__bar {
  display: none;
}
</style>
