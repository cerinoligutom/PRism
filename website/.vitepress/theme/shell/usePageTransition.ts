import { until } from "@vueuse/core";
import { nextTick, onBeforeUnmount, onMounted } from "vue";
import type { Router } from "vitepress";

/** The page changes after this many milliseconds, even if the browser never starts to fade. */
const START_TIMEOUT = 300;

function canFade(): boolean {
  return (
    typeof document.startViewTransition === "function" &&
    !window.matchMedia("(prefers-reduced-motion: reduce)").matches &&
    // The search fades out by itself, with the new page behind it.
    document.querySelector("dialog")?.checkVisibility() !== true
  );
}

/** Goes to the heading in the address, unless Back or Forward returns to a place on the page. */
function scrollToHeading(to: string): void {
  const state = window.history.state as { scrollPosition?: unknown } | null;
  if (typeof state?.scrollPosition === "number" && state.scrollPosition !== 0) return;
  const { hash } = new URL(to, window.location.href);
  if (hash !== "") document.getElementById(hash.slice(1))?.scrollIntoView({ block: "start" });
}

/** Resolves once the new page is in the document and at its place. */
async function arrival(router: Router, to: string): Promise<void> {
  const { pathname } = new URL(to, window.location.href);
  await until(() => router.route.path).toBe(pathname, { flush: "sync" });
  await nextTick();
  // VitePress goes to a heading in the next frame, and there is none until this is done.
  scrollToHeading(to);
}

/** Resolves once the browser has its picture of the old page. */
function fade(router: Router, to: string): Promise<void> {
  return new Promise((ready) => {
    const transition = document.startViewTransition(() => {
      ready();
      return arrival(router, to).catch(() => undefined);
    });
    transition.ready.catch(() => undefined); // the next transition took over
    setTimeout(ready, START_TIMEOUT);
  });
}

/** Lets one page fade into the next. */
export function usePageTransition(router: Router): void {
  let previous: Router["onAfterPageLoad"];
  onMounted(() => {
    previous = router.onAfterPageLoad;
    router.onAfterPageLoad = async (to) => {
      await previous?.(to);
      // An error in here would make the router show the page for a wrong address.
      if (canFade()) await fade(router, to).catch(() => undefined);
    };
  });
  onBeforeUnmount(() => {
    router.onAfterPageLoad = previous;
  });
}
