import type { PullRequestKey } from "@/api/types";

export function sameKey(a: PullRequestKey, b: PullRequestKey): boolean {
  return a.account_id === b.account_id && a.id === b.id;
}

/** One string for a key, for `:key`, maps and the route. */
export function keyText(key: PullRequestKey): string {
  return `${key.account_id}:${key.id}`;
}

/** The inverse of `keyText`, or null when the text isn't a key. */
export function keyFromText(text: string): PullRequestKey | null {
  const colon = text.indexOf(":");
  if (colon <= 0) return null;
  const accountText = text.slice(0, colon);
  const id = text.slice(colon + 1);
  if (id.length === 0 || !/^\d+$/.test(accountText)) return null;
  const accountId = Number(accountText);
  if (!Number.isSafeInteger(accountId) || accountId <= 0) return null;
  return { account_id: accountId, id };
}
