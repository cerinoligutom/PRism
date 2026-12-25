import { computed, type ComputedRef, type Ref } from "vue";

import type { PullRequestDetail, Row } from "@/api/types";
import { useJumpScroll } from "@/composables/useJumpScroll";
import { formatNumber } from "@/lib/format";
import { checksLabel } from "@/lib/signals";

export type JumpMark = "you" | "stop" | "running" | null;

export interface JumpLink {
  readonly id: string;
  readonly label: string;
  readonly count: number | null;
  readonly mark: JumpMark;
  /** What the cross or the ring means. */
  readonly tip?: string;
  readonly ariaLabel: string | null;
}

export interface PaneScrollOptions {
  readonly getContainer: () => HTMLElement | null;
  readonly getDetail: () => PullRequestDetail | null;
  readonly getRow: () => Row | null;
  readonly getNeedsYouCount: () => number;
  readonly getTimelineCount: () => number;
}

export interface PaneScrollController {
  readonly jumpLinks: ComputedRef<readonly JumpLink[]>;
  readonly activeSection: Ref<string | null>;
  updateActiveSection(): void;
  onPaneScroll(): void;
  scrollToSection(id: string): void;
  scrollToOffset(top: number): void;
  jumpHeight(): number;
  cancelProgrammaticScroll(): void;
  stop(): void;
}

function changesTip(count: number): string {
  return count === 1
    ? "A reviewer requested changes"
    : `${formatNumber(count)} reviewers requested changes`;
}

/** Jump links, their scroll targets and the section currently on screen. */
export function usePaneScroll(options: PaneScrollOptions): PaneScrollController {
  const jumpLinks = computed<readonly JumpLink[]>(() => {
    const value = options.getDetail();
    const row = options.getRow();
    if (value === null || row === null) return [];
    const links: JumpLink[] = [];
    const needsYou = options.getNeedsYouCount();
    if (needsYou > 0) {
      links.push({
        id: "needs-you",
        label: "Needs you",
        count: needsYou,
        mark: "you",
        ariaLabel: `Needs you, ${formatNumber(needsYou)}`,
      });
    }
    const threadCount = value.threads.filter((thread) => thread.state !== "needs_you").length;
    if (threadCount > 0) {
      links.push({
        id: "threads",
        label: "Threads",
        count: value.stats.threads > 0 ? value.stats.threads : value.threads.length,
        mark: null,
        ariaLabel: null,
      });
    }
    const hasDiscussion = value.description.trim() !== "" || value.stream.length > 0;
    if (hasDiscussion) {
      links.push({
        id: "discussion",
        label: "Discussion",
        count: value.stream.length > 0 ? value.stream.length : null,
        mark: null,
        ariaLabel: null,
      });
    }
    if (row.reviewers.length > 0) {
      const stopped = row.reviewers.filter((state) => state.progress === "changes_requested").length;
      const changes = stopped > 0;
      links.push({
        id: "reviewers",
        label: "Reviewers",
        count: row.reviewers.length,
        mark: changes ? "stop" : null,
        tip: changes ? changesTip(stopped) : undefined,
        ariaLabel: changes
          ? `Reviewers, ${formatNumber(row.reviewers.length)}, changes requested`
          : null,
      });
    }
    if (value.checks.length > 0) {
      const { checks } = row;
      if (checks.state === "failed") {
        links.push({
          id: "checks",
          label: "Checks",
          count: checks.failed > 0 ? checks.failed : null,
          mark: "stop",
          tip: checksLabel(checks),
          ariaLabel: `Checks, ${formatNumber(checks.failed)} failed`,
        });
      } else if (checks.state === "running") {
        const finished = checks.passed + checks.failed;
        links.push({
          id: "checks",
          label: "Checks",
          count: null,
          mark: "running",
          tip: checksLabel(checks),
          ariaLabel: `Checks, ${formatNumber(finished)} of ${formatNumber(checks.total)} finished`,
        });
      } else {
        links.push({
          id: "checks",
          label: "Checks",
          count: checks.total > 0 ? checks.total : value.checks.length,
          mark: null,
          ariaLabel: null,
        });
      }
    }
    if (options.getTimelineCount() > 0) {
      links.push({ id: "timeline", label: "Timeline", count: null, mark: null, ariaLabel: null });
    }
    return links;
  });

  const scroll = useJumpScroll({
    getContainer: options.getContainer,
    links: jumpLinks,
  });

  return {
    jumpLinks,
    activeSection: scroll.activeSection,
    updateActiveSection: scroll.updateActiveSection,
    onPaneScroll: scroll.onScroll,
    scrollToSection: scroll.scrollToSection,
    scrollToOffset: scroll.scrollToOffset,
    jumpHeight: scroll.jumpHeight,
    cancelProgrammaticScroll: scroll.cancelProgrammaticScroll,
    stop: scroll.stop,
  };
}
