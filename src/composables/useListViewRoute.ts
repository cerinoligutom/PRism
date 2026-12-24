import { computed } from "vue";
import { useRoute, useRouter } from "vue-router";

import type { Group, ListName, Sort, View } from "@/api/types";
import { asListName, listName } from "@/lib/lists";
import { isSort } from "@/lib/query";
import { useSettingsStore } from "@/stores/settings";

function queryText(value: unknown): string | null {
  if (typeof value === "string") return value;
  if (Array.isArray(value) && typeof value[0] === "string") return value[0];
  return null;
}

export function useListViewRoute() {
  const route = useRoute();
  const router = useRouter();
  const settings = useSettingsStore();

  const isViewRoute = computed(() => route.name === "view");
  const isListRoute = computed(() => route.name === "list");

  const view = computed<View | null>(() => {
    if (!isViewRoute.value) return null;
    const id = typeof route.params.id === "string" ? route.params.id : "";
    return settings.settings.views.find((item) => item.id === id) ?? null;
  });
  const viewMissing = computed(
    () => isViewRoute.value && settings.loaded && view.value === null,
  );

  const list = computed<ListName>(() => {
    if (isViewRoute.value) return view.value?.list ?? "all";
    const name = typeof route.params.name === "string" ? route.params.name : null;
    return asListName(name) ?? "all";
  });

  const queryValue = computed<string>(() => {
    const param = queryText(route.query.q);
    if (param !== null) return param;
    if (isViewRoute.value && view.value !== null) return view.value.query;
    return "";
  });

  const sortValue = computed<Sort>(() => {
    const param = queryText(route.query.sort);
    if (param !== null && isSort(param)) return param;
    if (isViewRoute.value && view.value !== null) return view.value.sort;
    return "updated";
  });

  const groupValue = computed<Group>(() => {
    const param = queryText(route.query.group);
    if (param === "none" || param === "repository") return param;
    if (isViewRoute.value && view.value !== null) return view.value.group;
    return "none";
  });

  const pageTitle = computed(() => {
    if (isViewRoute.value) return view.value?.name ?? "View";
    return listName(list.value);
  });

  function setRouteParams(
    values: { q?: string; sort?: Sort; group?: Group },
    mode: "push" | "replace",
  ): void {
    const next: Record<string, string | string[]> = {};
    for (const [name, value] of Object.entries(route.query)) {
      if (name === "q" || name === "sort" || name === "group") continue;
      if (typeof value === "string") next[name] = value;
      else if (Array.isArray(value)) {
        next[name] = value.filter((item): item is string => typeof item === "string");
      }
    }
    next.q = values.q ?? queryValue.value;
    next.sort = values.sort ?? sortValue.value;
    next.group = values.group ?? groupValue.value;
    const location = { path: route.path, query: next, hash: route.hash };
    if (mode === "push") void router.push(location);
    else void router.replace(location);
  }

  const queryModel = computed<string>({
    get: () => queryValue.value,
    set: (value) => setRouteParams({ q: value }, "replace"),
  });

  function onChipUpdate(value: string): void {
    setRouteParams({ q: value }, "push");
  }

  function onSort(value: Sort): void {
    setRouteParams({ sort: value }, "push");
  }

  function onGroup(value: Group): void {
    setRouteParams({ group: value }, "push");
  }

  function clearSearch(): void {
    setRouteParams({ q: "" }, "push");
    const input = document.querySelector<HTMLInputElement>("[data-search-input]");
    input?.focus();
  }

  return {
    route,
    isViewRoute,
    isListRoute,
    view,
    viewMissing,
    list,
    pageTitle,
    queryValue,
    sortValue,
    groupValue,
    queryModel,
    onChipUpdate,
    onSort,
    onGroup,
    clearSearch,
  };
}
