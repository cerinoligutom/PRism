import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, useTemplateRef, watch } from "vue";
import { useData, useRouter, withBase } from "vitepress";
import localSearchIndex from "@localSearchIndex";
import { loadLocalSearchIndex } from "vitepress/dist/client/theme-default/support/local-search.js";

export interface SearchHit {
  readonly id: string;
  readonly title: string;
  readonly titles: readonly string[];
}

type SearchIndex = ReturnType<typeof loadLocalSearchIndex>;

const MAX_RESULTS = 10;

/** Allows a typo in a longer word. A short one would find half the docs: "sso" is close to "so". */
function typos(term: string): number | boolean {
  return term.length > 4 ? 0.2 : false;
}

function readText(value: unknown): string {
  return typeof value === "string" ? value : "";
}

function readTitles(value: unknown): readonly string[] {
  if (!Array.isArray(value)) return [];
  return value.filter((item): item is string => typeof item === "string");
}

function toHit(result: {
  readonly id?: unknown;
  readonly title?: unknown;
  readonly titles?: unknown;
}): SearchHit {
  return {
    id: readText(result.id),
    title: readText(result.title),
    titles: readTitles(result.titles),
  };
}

function isTyping(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.isContentEditable) return true;
  return ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName);
}

/** Opens the docs search dialog, loads the local index on first open, and drives its keys. */
export function useSiteSearch() {
  const { localeIndex } = useData();
  const router = useRouter();
  const dialog = useTemplateRef<HTMLDialogElement>("dialog");
  const input = useTemplateRef<HTMLInputElement>("input");
  const resultsList = useTemplateRef<HTMLUListElement>("resultsList");
  const query = ref("");
  const results = shallowRef<readonly SearchHit[]>([]);
  const active = ref(-1);
  const indexLoaded = ref(false);
  const index = shallowRef<SearchIndex | null>(null);
  let loading: Promise<SearchIndex | null> | null = null;
  let opener: HTMLElement | null = null;

  function pageOf(hit: SearchHit): string {
    return hit.titles[0] ?? "";
  }

  const activeResultId = computed(() =>
    results.value.length > 0 && active.value >= 0
      ? `site-search-option-${active.value}`
      : undefined,
  );

  const showNothing = computed(
    () => query.value.trim() !== "" && indexLoaded.value && results.value.length === 0,
  );

  async function loadIndex(): Promise<SearchIndex | null> {
    if (index.value !== null) return index.value;
    const loader = localSearchIndex[localeIndex.value];
    if (loader === undefined) return null;
    if (loading === null) {
      loading = loader().then((module) => loadLocalSearchIndex(module.default));
    }
    index.value = await loading;
    indexLoaded.value = true;
    return index.value;
  }

  function revealActive(): void {
    void nextTick(() => {
      const list = resultsList.value;
      const position = active.value;
      if (list === null || position < 0) return;
      const option = list.children[position];
      if (option instanceof HTMLElement) option.scrollIntoView({ block: "nearest" });
    });
  }

  function updateResults(): void {
    const term = query.value.trim();
    const current = index.value;
    if (term === "" || current === null) {
      results.value = [];
      active.value = -1;
      return;
    }
    // Each word narrows it down, unless nothing has all of them.
    const all = current.search(term, { combineWith: "AND", fuzzy: typos });
    const found = all.length > 0 ? all : current.search(term, { fuzzy: typos });
    const hits = found.slice(0, MAX_RESULTS).map((result) => toHit(result));
    results.value = hits;
    active.value = hits.length > 0 ? 0 : -1;
    revealActive();
  }

  async function ensureIndex(): Promise<void> {
    if (index.value !== null) return;
    const loaded = await loadIndex();
    if (loaded !== null) updateResults();
  }

  function open(): void {
    const element = dialog.value;
    if (element === null || element.open) return;
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    element.showModal();
    // Focus right away, so a letter typed straight after "/" isn't lost.
    input.value?.focus();
    input.value?.select();
    void ensureIndex();
  }

  function close(): void {
    const element = dialog.value;
    if (element === null || !element.open) return;
    element.close();
    // Safari leaves the focus in the field until the dialog has faded out, and "/" would go there.
    input.value?.blur();
  }

  function onClose(): void {
    query.value = "";
    results.value = [];
    active.value = -1;
    const target = opener;
    opener = null;
    if (target?.isConnected) target.focus();
  }

  function onDialogClick(event: MouseEvent): void {
    if (event.target === dialog.value) close();
  }

  function choose(hit: SearchHit): void {
    close();
    void router.go(withBase(hit.id));
  }

  function chooseActive(): void {
    const hit = results.value[active.value];
    if (hit !== undefined) choose(hit);
  }

  function move(step: number): void {
    const count = results.value.length;
    if (count === 0) return;
    const from = active.value < 0 ? 0 : active.value;
    active.value = (from + step + count) % count;
    revealActive();
  }

  function setActive(position: number): void {
    if (active.value !== position) active.value = position;
  }

  function onInputKeydown(event: KeyboardEvent): void {
    if (event.isComposing) return;
    if (event.key === "Escape") {
      event.preventDefault();
      close();
    } else if (event.key === "ArrowDown") {
      event.preventDefault();
      move(1);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      move(-1);
    } else if (event.key === "Enter" && results.value.length > 0) {
      event.preventDefault();
      chooseActive();
    }
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.defaultPrevented || event.isComposing) return;
    const key = event.key.toLowerCase();
    if (key === "k" && (event.metaKey || event.ctrlKey) && !event.altKey && !event.shiftKey) {
      event.preventDefault();
      if (dialog.value?.open) input.value?.focus();
      else open();
      return;
    }
    if (
      event.key === "/" &&
      !event.metaKey &&
      !event.ctrlKey &&
      !event.altKey &&
      !isTyping(event.target)
    ) {
      if (dialog.value?.open) return;
      event.preventDefault();
      open();
    }
  }

  watch(query, updateResults);

  onMounted(() => {
    window.addEventListener("keydown", onKeydown);
  });

  onBeforeUnmount(() => {
    window.removeEventListener("keydown", onKeydown);
  });

  return {
    query,
    results,
    active,
    activeResultId,
    showNothing,
    pageOf,
    open,
    close,
    onClose,
    onDialogClick,
    choose,
    setActive,
    onInputKeydown,
  };
}
