import { computed, onBeforeUnmount, ref, watch, type ComputedRef, type Ref } from "vue";

import type { PullRequestDetail, Row } from "@/api/types";
import { formatNumber } from "@/lib/format";

export type JumpMark = "you" | "stop" | "running" | null;

export interface JumpLink {
  readonly id: string;
  readonly label: string;
  readonly count: number | null;
  readonly mark: JumpMark;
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

function prefersReducedMotion(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/** Jump links, their scroll targets and the section currently on screen. */
export function usePaneScroll(options: PaneScrollOptions): PaneScrollController {
  const activeSection = ref<string | null>(null);
  let programmaticScroll = false;
  let pinnedSection: string | null = null;
  let scrollSettleTimer: number | null = null;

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
      const changes = row.reviewers.some((state) => state.progress === "changes_requested");
      links.push({
        id: "reviewers",
        label: "Reviewers",
        count: row.reviewers.length,
        mark: changes ? "stop" : null,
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
          ariaLabel: `Checks, ${formatNumber(checks.failed)} failed`,
        });
      } else if (checks.state === "running") {
        const finished = checks.passed + checks.failed;
        links.push({
          id: "checks",
          label: "Checks",
          count: null,
          mark: "running",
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

  function scheduleScrollSettle(delay: number): void {
    if (scrollSettleTimer !== null) window.clearTimeout(scrollSettleTimer);
    scrollSettleTimer = window.setTimeout(() => {
      scrollSettleTimer = null;
      programmaticScroll = false;
    }, delay);
  }

  function isAtBottom(container: HTMLElement): boolean {
    if (container.scrollTop <= 0) return false;
    return container.scrollTop + container.clientHeight >= container.scrollHeight - 1;
  }

  function barBottom(container: HTMLElement): number {
    const jump = container.querySelector<HTMLElement>(".jump");
    if (jump !== null) return jump.getBoundingClientRect().bottom;
    return container.getBoundingClientRect().top;
  }

  function computeActiveSection(): void {
    const container = options.getContainer();
    if (container === null) {
      activeSection.value = null;
      return;
    }
    const links = jumpLinks.value;
    if (links.length === 0) {
      activeSection.value = null;
      return;
    }
    const parts = new Map<string | undefined, DOMRect>();
    for (const el of container.querySelectorAll<HTMLElement>("[data-jump-section]")) {
      parts.set(el.dataset.jumpSection, el.getBoundingClientRect());
    }
    // A wide pane has a second column beside the first. How far somebody has read, the first one says.
    const left = Math.min(...Array.from(parts.values(), (rect) => rect.left));
    const column = links.filter((link) => parts.get(link.id)?.left === left);
    const bottom = barBottom(container);
    const read = column.filter((link) => {
      const rect = parts.get(link.id);
      return rect !== undefined && (rect.top < bottom || (rect.top === bottom && rect.height > 0));
    });
    const chosen = isAtBottom(container) ? column.at(-1) : (read.at(-1) ?? column[0]);
    activeSection.value = (chosen ?? links[0])?.id ?? null;
  }

  function updateActiveSection(): void {
    if (programmaticScroll) {
      scheduleScrollSettle(150);
      return;
    }
    if (pinnedSection !== null && jumpLinks.value.some((link) => link.id === pinnedSection)) {
      activeSection.value = pinnedSection;
      return;
    }
    pinnedSection = null;
    computeActiveSection();
  }

  function onPaneScroll(): void {
    if (programmaticScroll) {
      scheduleScrollSettle(150);
      return;
    }
    pinnedSection = null;
    computeActiveSection();
  }

  function jumpHeight(): number {
    const container = options.getContainer();
    if (container === null) return 0;
    const jump = container.querySelector<HTMLElement>(".jump");
    return jump?.getBoundingClientRect().height ?? 0;
  }

  function scrollContainerTo(top: number): void {
    const container = options.getContainer();
    if (container === null) return;
    const clamped = Math.max(0, top);
    container.scrollTo({
      top: clamped,
      behavior: prefersReducedMotion() ? "auto" : "smooth",
    });
  }

  /** A narrow pane has no room for all links, so the current one is brought into view. */
  function showActiveLink(): void {
    const bar = options.getContainer()?.querySelector<HTMLElement>(".jump") ?? null;
    const link = bar?.querySelector<HTMLElement>(".on") ?? null;
    if (bar === null || link === null) return;
    const inset = Number.parseFloat(getComputedStyle(bar).paddingLeft);
    const box = bar.getBoundingClientRect();
    const rect = link.getBoundingClientRect();
    if (rect.left < box.left + inset) bar.scrollLeft -= box.left + inset - rect.left;
    else if (rect.right > box.right - inset) bar.scrollLeft += rect.right - box.right + inset;
  }

  watch(activeSection, showActiveLink, { flush: "post" });

  function scrollToSection(id: string): void {
    const container = options.getContainer();
    if (container === null) return;
    const target = Array.from(
      container.querySelectorAll<HTMLElement>("[data-jump-section]"),
    ).find((el) => el.dataset.jumpSection === id);
    if (target === undefined) return;
    const top =
      target.getBoundingClientRect().top -
      container.getBoundingClientRect().top +
      container.scrollTop -
      jumpHeight() -
      8;
    scrollContainerTo(top);
    activeSection.value = id;
    pinnedSection = id;
    programmaticScroll = true;
    scheduleScrollSettle(500);
  }

  function cancelProgrammaticScroll(): void {
    if (!programmaticScroll && pinnedSection === null) return;
    programmaticScroll = false;
    pinnedSection = null;
    if (scrollSettleTimer !== null) {
      window.clearTimeout(scrollSettleTimer);
      scrollSettleTimer = null;
    }
  }

  function stop(): void {
    if (scrollSettleTimer !== null) {
      window.clearTimeout(scrollSettleTimer);
      scrollSettleTimer = null;
    }
  }

  onBeforeUnmount(stop);

  return {
    jumpLinks,
    activeSection,
    updateActiveSection,
    onPaneScroll,
    scrollToSection,
    scrollToOffset: scrollContainerTo,
    jumpHeight,
    cancelProgrammaticScroll,
    stop,
  };
}
