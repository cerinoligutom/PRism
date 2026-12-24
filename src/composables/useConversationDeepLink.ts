import { shallowRef, type ShallowRef } from "vue";

import type { Notification } from "@/stores/notifications";

/**
 * What a pull request's conversation should open on: the unit (ADR 0031/0033)
 * that the clicked notification is about.
 */
export interface ConversationTarget {
  readonly pullRequestId: number;
  readonly unitKind: Notification["unit_kind"];
  /** The review thread's `node_id` when `unitKind` is `'thread'`. */
  readonly unitRef: string | null;
}

/**
 * Module-level singleton ref rather than a Pinia store: the state is a single
 * transient pointer with no actions worth a store, and the producers (a row in
 * the inbox, and a click on a toast) and the consumer
 * (`PullRequestConversation`) live in different component trees that don't share
 * a prop seam.
 */
const pending = shallowRef<ConversationTarget | null>(null);

/**
 * Stable DOM id for a thread card, keyed on its GraphQL `node_id`. The list
 * renders this as the card's `:id` and the conversation surface resolves it
 * via `document.getElementById` to scroll. The node_id is base64-ish and may
 * carry `=`; CSS.escape isn't needed because we go through `getElementById`
 * (an exact-string lookup), not a selector.
 */
export function threadAnchorId(nodeId: string): string {
  return `thread-${nodeId}`;
}

export interface ConversationDeepLink {
  readonly pending: Readonly<ShallowRef<ConversationTarget | null>>;
  /** Record where to go once the pull request's conversation is there. */
  setPending(target: ConversationTarget): void;
  /** Read and clear the target. One for another pull request is left alone. */
  takePending(pullRequestId: number): ConversationTarget | null;
}

export function useConversationDeepLink(): ConversationDeepLink {
  function setPending(target: ConversationTarget): void {
    pending.value = target;
  }

  function takePending(pullRequestId: number): ConversationTarget | null {
    const target = pending.value;
    if (target?.pullRequestId !== pullRequestId) return null;
    pending.value = null;
    return target;
  }

  return { pending, setPending, takePending };
}
