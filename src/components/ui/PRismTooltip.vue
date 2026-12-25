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

type TooltipAlign = "start" | "center" | "end";

interface Props {
  text?: string;
  /** Above the text, such as the name of what the text explains. */
  title?: string;
  /** Below the text, and smaller. */
  note?: string;
  align?: TooltipAlign;
  asChild?: boolean;
  disabled?: boolean;
}

const DELAY_MS = 200;
/** How far it is from its icon, and at least from the edges of the window. */
const GAP = 4;
const EDGE = 8;

const props = withDefaults(defineProps<Props>(), {
  align: "center",
  asChild: false,
  disabled: false,
});
</script>

<template>
  <slot v-if="props.disabled" />
  <TooltipProvider
    v-else
    :delay-duration="DELAY_MS"
    disable-hoverable-content
    ignore-non-keyboard-focus
  >
    <TooltipRoot>
      <TooltipTrigger :as-child="props.asChild">
        <slot />
      </TooltipTrigger>
      <TooltipPortal>
        <TooltipContent
          class="prism-tooltip__content"
          side="top"
          :align="props.align"
          :side-offset="GAP"
          :collision-padding="EDGE"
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
          <TooltipArrow class="prism-tooltip__arrow" rounded :width="12" :height="6" />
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
/*
  It lies over what's above its icon, often something to click, so the mouse
  goes through it. Reka switches that back on inline in an open popover.
*/
[data-reka-popper-content-wrapper]:has(> .prism-tooltip__content),
.prism-tooltip__content {
  pointer-events: none !important;
}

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

/* It interrupts the border it starts at, and its outline keeps it apart from the text below. */
.prism-tooltip__arrow {
  margin-top: -1px;
  fill: var(--bg-3);
  stroke: var(--border-2);
}
</style>
