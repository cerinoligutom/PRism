<script setup lang="ts">
import {
  TooltipArrow,
  TooltipContent,
  TooltipPortal,
  TooltipProvider,
  TooltipRoot,
  TooltipTrigger,
} from "reka-ui";

import PRismTipText from "@/components/ui/PRismTipText.vue";

type TooltipSide = "top" | "right" | "bottom" | "left";
type TooltipAlign = "start" | "center" | "end";

interface Props {
  text?: string;
  /** Above the text, such as the name of what the text explains. */
  title?: string;
  /** Below the text, and smaller. */
  note?: string;
  side?: TooltipSide;
  align?: TooltipAlign;
  sideOffset?: number;
  delayDuration?: number;
  asChild?: boolean;
  disabled?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  side: "top",
  align: "center",
  sideOffset: 6,
  delayDuration: 200,
  asChild: false,
  disabled: false,
});
</script>

<template>
  <slot v-if="props.disabled" />
  <TooltipProvider
    v-else
    :delay-duration="props.delayDuration"
    :disable-hoverable-content="false"
    ignore-non-keyboard-focus
  >
    <TooltipRoot>
      <TooltipTrigger :as-child="props.asChild">
        <slot />
      </TooltipTrigger>
      <TooltipPortal>
        <TooltipContent
          class="prism-tooltip__content"
          :class="{ 'prism-tooltip__content--left': props.side === 'left' }"
          :side="props.side"
          :align="props.align"
          :side-offset="props.sideOffset"
        >
          <slot name="content">
            <PRismTipText
              v-if="props.title || props.note"
              :title="props.title"
              :text="props.text ?? ''"
              :note="props.note"
            />
            <template v-else>{{ props.text }}</template>
          </slot>
          <TooltipArrow class="prism-tooltip__arrow" :width="10" :height="5" />
        </TooltipContent>
      </TooltipPortal>
    </TooltipRoot>
  </TooltipProvider>
</template>

<!--
  Styles are global (no `scoped`) because Reka's `TooltipPortal` teleports
  the content node to `document.body`, and Vue's scoped `data-v-*` attribute
  selectors don't reliably follow it across the portal. The BEM class names
  (`prism-tooltip__content` / `prism-tooltip__arrow`) are unique enough not
  to need scoping.
-->
<style>
.prism-tooltip__content {
  background: var(--bg-3);
  color: var(--text);
  border: 1px solid var(--border-2);
  padding: 8px 10px;
  border-radius: var(--r-2);
  font-size: var(--fs-12);
  line-height: var(--lh-body);
  white-space: pre-line;
  max-width: 260px;
  box-shadow: var(--shadow-2);
  z-index: 80;
}

/* Fits between the icons at the start of a row and the edge of the window. */
.prism-tooltip__content--left {
  max-width: 220px;
}

.prism-tooltip__arrow {
  fill: var(--bg-3);
}
</style>
