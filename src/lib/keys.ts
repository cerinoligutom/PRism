import type { PullRequestKey } from "@/api/types";

export function sameKey(a: PullRequestKey, b: PullRequestKey): boolean {
  return a.account_id === b.account_id && a.id === b.id;
}

/** One string for a key, for `:key`, maps and the route. */
export function keyText(key: PullRequestKey): string {
  return `${key.account_id}:${key.id}`;
}
