import { computed, nextTick } from "vue";
import { useRoute, useRouter } from "vue-router";

import type { PullRequestKey } from "@/api/types";
import { keyFromText, keyText } from "@/lib/keys";
import { focusTitle, pageRowElements, titleForRow } from "@/lib/rowElements";
import { copyQueryExcept, hasPane, queryText } from "@/lib/routing";

export interface OpenPullRequestState {
  readonly key: PullRequestKey;
  readonly ask: string | null;
}

export function parsePrQuery(value: unknown): PullRequestKey | null {
  const text = queryText(value);
  if (text === null) return null;
  return keyFromText(text);
}

/** The row on the current page that belongs to a pull request. */
export function findRowElement(
  key: PullRequestKey,
  ask: string | null = null,
): HTMLElement | null {
  const wanted = keyText(key);
  const matches = pageRowElements().filter((element) => element.dataset.rowKey === wanted);
  if (ask !== null) {
    const exact = matches.find((element) => (element.dataset.rowAsk ?? "") === ask);
    if (exact !== undefined) return exact;
  }
  return matches[0] ?? null;
}

export function focusTitleByKey(key: PullRequestKey, ask: string | null = null): boolean {
  const row = findRowElement(key, ask);
  const title = row === null ? null : titleForRow(row);
  if (title === null) return false;
  focusTitle(title);
  return true;
}

export interface OpenPullRequestOptions {
  /** Replace the current history entry instead of adding one. */
  readonly replace?: boolean;
}

export function useOpenPullRequest() {
  const route = useRoute();
  const router = useRouter();

  const current = computed<OpenPullRequestState | null>(() => {
    const key = parsePrQuery(route.query.pr);
    if (key === null) return null;
    const ask = queryText(route.query.ask);
    return { key, ask: ask === null || ask.length === 0 ? null : ask };
  });

  function baseQuery(): Record<string, string | string[]> {
    return copyQueryExcept(route.query, ["pr", "ask"]);
  }

  async function open(
    key: PullRequestKey,
    ask?: string | null,
    options: OpenPullRequestOptions = {},
  ): Promise<void> {
    const here = hasPane(route.path);
    const query = here ? baseQuery() : {};
    query.pr = keyText(key);
    if (ask !== undefined && ask !== null && ask.length > 0) query.ask = ask;
    const location = here ? { path: route.path, query, hash: route.hash } : { path: "/", query };
    if (options.replace === true) await router.replace(location);
    else await router.push(location);
  }

  async function close(): Promise<void> {
    await router.replace({ path: route.path, query: baseQuery(), hash: route.hash });
  }

  async function closeAndRestoreFocus(): Promise<void> {
    const state = current.value;
    const key = state?.key ?? null;
    const ask = state?.ask ?? null;
    await close();
    await nextTick();
    if (key !== null) focusTitleByKey(key, ask);
  }

  return { current, open, close, closeAndRestoreFocus };
}
