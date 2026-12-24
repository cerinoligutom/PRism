import { computed } from "vue";
import { useRoute, useRouter } from "vue-router";

import type { PullRequestKey } from "@/api/types";
import { keyFromText, keyText } from "@/lib/keys";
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

  return { current, open, close };
}
