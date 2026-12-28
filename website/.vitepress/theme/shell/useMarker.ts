import { onBeforeUnmount, onMounted, ref, watch, type Ref } from "vue";

export interface MarkerOptions {
  readonly root: Ref<HTMLElement | null>;
  readonly field: Ref<HTMLElement | null>;
  /** Changes when the entry may have changed. */
  readonly trigger: () => unknown;
}

export function useMarker(options: MarkerOptions): Ref<boolean> {
  const ready = ref(false);
  let last: HTMLElement | null = null;
  let hidden = false;
  let observer: ResizeObserver | undefined;

  function place(): void {
    const root = options.root.value;
    const field = options.field.value;
    if (root === null || field === null) {
      hidden = true;
      return;
    }
    const target = root.querySelector<HTMLElement>("[aria-current]");
    if (target === null) return;
    if (root.offsetWidth === 0 || target.offsetHeight === 0) {
      hidden = true;
      return;
    }
    const instant = !ready.value || hidden || target === last;
    // offsetTop and offsetHeight round to whole pixels; keep the subpixel edges.
    const box = root.getBoundingClientRect();
    const item = target.getBoundingClientRect();
    field.style.transitionDuration = instant ? "0s" : "";
    field.style.transform = `translateY(${item.top - box.top + root.scrollTop}px)`;
    field.style.height = `${item.height}px`;
    last = target;
    hidden = false;
    ready.value = true;
  }

  function observe(root: HTMLElement | null): void {
    observer?.disconnect();
    observer = undefined;
    if (root === null) return;
    observer = new ResizeObserver(place);
    observer.observe(root);
  }

  watch(
    () => options.root.value,
    (root) => {
      observe(root);
      place();
    },
    { flush: "post" },
  );
  watch(options.trigger, place, { flush: "post" });

  onMounted(() => {
    observe(options.root.value);
    place();
    void document.fonts.ready.then(place);
  });

  onBeforeUnmount(() => {
    observer?.disconnect();
  });

  return ready;
}
