import { computed } from "vue";
import { useRoute, useRouter } from "vue-router";

import type { PullRequestKey } from "@/api/types";
import { keyText } from "@/lib/keys";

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
  const colon = text.indexOf(":");
  if (colon <= 0) return null;
  const accountText = text.slice(0, colon);
  const id = text.slice(colon + 1);
  if (id.length === 0 || !/^\d+$/.test(accountText)) return null;
  const accountId = Number(accountText);
  if (!Number.isSafeInteger(accountId) || accountId <= 0) return null;
  return { account_id: accountId, id };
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

  async function open(key: PullRequestKey, ask?: string | null): Promise<void> {
    const query = baseQuery();
    query.pr = keyText(key);
    if (ask !== undefined && ask !== null && ask.length > 0) query.ask = ask;
    await router.push({ path: route.path, query, hash: route.hash });
  }

  async function close(): Promise<void> {
    await router.replace({ path: route.path, query: baseQuery(), hash: route.hash });
  }

  return { current, open, close };
}
