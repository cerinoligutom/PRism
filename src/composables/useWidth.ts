import { onMounted, ref, type Ref } from "vue";
import { useResizeObserver } from "@vueuse/core";

import { textScale } from "@/lib/rem";

/**
 * How wide an element is, in pixels of the default text size. 0 until it's mounted.
 *
 * It's for the layout of a whole page. A query container around something that scrolls
 * would do the same in CSS, but WebKit lays out what's in one before it knows a row that
 * has just moved, and a page that's scrolled to its end then jumps by that row's height.
 */
export function useWidth(element: Readonly<Ref<HTMLElement | null>>): Readonly<Ref<number>> {
  const width = ref(0);

  function measure(): void {
    if (element.value === null) return;
    width.value = element.value.getBoundingClientRect().width / textScale();
  }

  onMounted(measure);
  useResizeObserver(element, measure);

  return width;
}
