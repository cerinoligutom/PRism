import { computed, toValue, type ComputedRef, type MaybeRefOrGetter } from "vue";

import { useConversationStore } from "@/stores/conversation";
import { useDashboardStore } from "@/stores/dashboard";
import type { PullRequestSummary } from "@/types/conversation";

/**
 * An open PR's own details, for the header above its conversation. Its row in
 * the list has them right away. Once a refresh takes the PR off the list, e.g.
 * because it was merged, they come from the conversation.
 */
export function usePullRequestSummary(
  id: MaybeRefOrGetter<number | null>,
): ComputedRef<PullRequestSummary | null> {
  const dashboard = useDashboardStore();
  const conversations = useConversationStore();
  return computed(() => {
    const pullRequestId = toValue(id);
    if (pullRequestId === null) return null;
    return (
      dashboard.pullRequests.find((pr) => pr.id === pullRequestId) ??
      conversations.cache.get(pullRequestId)?.pull_request ??
      null
    );
  });
}
