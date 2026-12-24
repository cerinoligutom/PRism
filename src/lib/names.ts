import type { PullRequestKey, Row } from "@/api/types";
import { sameKey } from "@/lib/keys";

/** GitHub keeps what people wrote when their account goes, without a name. */
export const DELETED_ACCOUNT = "A deleted account";
/** GitHub names a reviewer only to those who may know. */
export const HIDDEN_REVIEWER = "A hidden reviewer";

/** Who opened it. "you" for your own, and the bot for its work that's assigned to you. */
export function authorName(row: Readonly<Pick<Row, "author" | "is_yours">>): string {
  if (row.is_yours && row.author?.is_bot !== true) return "you";
  return row.author?.login ?? DELETED_ACCOUNT;
}

/** The way GitHub writes it, `acme/web #482`. */
export function pullRequestName(
  pullRequest: Readonly<Pick<Row, "owner" | "repo" | "number">>,
): string {
  return `${pullRequest.owner}/${pullRequest.repo} #${pullRequest.number}`;
}

/** Names a single one and counts several. */
export function pullRequestsText(
  keys: readonly PullRequestKey[],
  rows: readonly Row[],
): string {
  const [only, ...others] = keys;
  if (only === undefined || others.length > 0) return `${keys.length} pull requests`;
  const row = rows.find((item) => sameKey(item.key, only));
  return row === undefined ? "the pull request" : pullRequestName(row);
}
