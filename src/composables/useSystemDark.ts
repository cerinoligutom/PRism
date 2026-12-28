import { useMutationObserver, usePreferredDark } from "@vueuse/core";
import { computed, ref, type Ref } from "vue";

/** The website around the demo, when it's shown in a frame there. */
function pageAround(): HTMLElement | undefined {
  if (import.meta.env.MODE !== "demo" || window.parent === window) return undefined;
  try {
    return window.parent.document.documentElement;
  } catch {
    return undefined; // Another website shows it.
  }
}

function chosenTheme(page: HTMLElement): boolean | undefined {
  const theme = page.dataset.theme;
  if (theme === "dark") return true;
  if (theme === "light") return false;
  return undefined;
}

/** Whether the system is dark. On the website, that's what someone chose there. */
export function useSystemDark(): Readonly<Ref<boolean>> {
  const page = pageAround();
  const preferredDark = usePreferredDark();
  if (page === undefined) return preferredDark;
  const chosen = ref<boolean | undefined>(chosenTheme(page));
  useMutationObserver(
    page,
    () => {
      chosen.value = chosenTheme(page);
    },
    { attributes: true, attributeFilter: ["data-theme"] },
  );
  return computed(() => chosen.value ?? preferredDark.value);
}
