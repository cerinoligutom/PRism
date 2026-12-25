<script setup lang="ts">
import { computed, ref, watch } from "vue";

import type { Row } from "@/api/types";
import LegendPopover from "@/components/shell/LegendPopover.vue";
import ListBanners from "@/components/shell/ListBanners.vue";
import PageHead from "@/components/shell/PageHead.vue";
import PageWithPane from "@/components/shell/PageWithPane.vue";
import SearchField from "@/components/shell/SearchField.vue";
import { useRowFocus } from "@/composables/useRowFocus";
import ViewOptionsPopover from "@/components/shell/ViewOptionsPopover.vue";

const props = withDefaults(
  defineProps<{
    title: string;
    summary?: string;
    search?: string;
    searchPlaceholder?: string;
    showSections?: boolean;
    rows?: readonly Row[];
    empty?: boolean;
    /** What the list shows. It starts at the top again when this changes. */
    context?: string;
  }>(),
  {
    summary: "",
    search: "",
    searchPlaceholder: "Search or filter",
    showSections: false,
    rows: undefined,
    empty: false,
    context: "",
  },
);

const emit = defineEmits<{
  "update:search": [value: string];
}>();

const listEl = ref<HTMLElement | null>(null);
const scrollEl = ref<HTMLElement | null>(null);
useRowFocus(listEl);

watch(
  () => props.context,
  () => {
    if (scrollEl.value !== null) scrollEl.value.scrollTop = 0;
  },
  { flush: "post" },
);

const searchModel = computed<string>({
  get: () => props.search,
  set: (value) => emit("update:search", value),
});
</script>

<template>
  <PageWithPane :rows="props.rows">
    <main ref="listEl" class="list">
      <PageHead :title="props.title" :summary="props.summary">
        <slot name="actions">
          <SearchField v-model="searchModel" :placeholder="props.searchPlaceholder" />
          <LegendPopover />
          <ViewOptionsPopover :show-sections="props.showSections" />
        </slot>
      </PageHead>

      <ListBanners />

      <div v-if="$slots.toolbar" class="list__toolbar">
        <slot name="toolbar" />
      </div>

      <div v-if="props.empty" class="list__empty">
        <slot name="empty" />
      </div>
      <div v-else ref="scrollEl" class="list__scroll scroll">
        <slot />
      </div>
    </main>
  </PageWithPane>
</template>

<style scoped>
.list {
  --head-height: 34px;
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  background: var(--bg-1);
  container: list / inline-size;
}

.list__toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 8px 16px 8px 20px;
  border-bottom: 1px solid var(--border-1);
  flex: none;
}

:root[data-density="compact"] .list { --head-height: 30px; }

.list__scroll {
  flex: 1;
  min-height: 0;
  padding-bottom: 32px;
  /* A group's head sticks to the top, so a row that gets the focus stays below it. */
  scroll-padding-top: var(--head-height);
}

.list__empty {
  flex: 1;
  min-height: 0;
  display: flex;
}
</style>
