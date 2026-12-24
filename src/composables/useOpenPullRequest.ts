import { computed } from "vue";
import { useRoute, useRouter } from "vue-router";

import type { PullRequestKey } from "@/api/types";
import { keyFromText, keyText } from "@/lib/keys";

export interface OpenPullRequestState {
  readonly key: PullRequestKey;
  readonly ask: string | null;
}

function queryString(value: unknown): string | null {
  if (typeof value === "string") return value;
  if (Array.isArray(value) && typeof value[0] === "string") return value[0];
  return null;
}

export function parsePrQuery(value: unknown): PullRequestKey | null {
  const text = queryString(value);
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
    const ask = queryString(route.query.ask);
    return { key, ask: ask === null || ask.length === 0 ? null : ask };
  });

  function baseQuery(): Record<string, string | string[]> {
    const result: Record<string, string | string[]> = {};
    for (const [name, value] of Object.entries(route.query)) {
      if (name === "pr" || name === "ask") continue;
      if (typeof value === "string") result[name] = value;
      else if (Array.isArray(value)) {
        result[name] = value.filter((item): item is string => typeof item === "string");
      }
    }
    return result;
  }

  async function open(
    key: PullRequestKey,
    ask?: string | null,
    options: OpenPullRequestOptions = {},
  ): Promise<void> {
    const query = baseQuery();
    query.pr = keyText(key);
    if (ask !== undefined && ask !== null && ask.length > 0) query.ask = ask;
    const location = { path: route.path, query, hash: route.hash };
    if (options.replace === true) await router.replace(location);
    else await router.push(location);
  }

  async function close(): Promise<void> {
    await router.replace({ path: route.path, query: baseQuery(), hash: route.hash });
  }

  return { current, open, close };
}
