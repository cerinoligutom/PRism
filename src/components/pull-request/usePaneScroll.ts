import { computed, onBeforeUnmount, ref, type ComputedRef, type Ref } from "vue";

import type { PullRequestDetail, Row } from "@/api/types";

export interface JumpLink {
  readonly id: string;
  readonly label: string;
  readonly count: number | null;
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
  scrollToSection(id: string): void;
  scrollToOffset(top: number): void;
  jumpHeight(): number;
  cancelProgrammaticScroll(): void;
  stop(): void;
}

function prefersReducedMotion(): boolean {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") return false;
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/** Jump links, their scroll targets and the section currently on screen. */
export function usePaneScroll(options: PaneScrollOptions): PaneScrollController {
  const activeSection = ref<string | null>(null);
  let programmaticScroll = false;
  let scrollSettleTimer: number | null = null;

  const jumpLinks = computed<readonly JumpLink[]>(() => {
    const value = options.getDetail();
    const row = options.getRow();
    if (value === null || row === null) return [];
    const links: JumpLink[] = [];
    const needsYou = options.getNeedsYouCount();
    if (needsYou > 0) links.push({ id: "needs-you", label: "Needs you", count: needsYou });
    const threadCount = value.threads.filter((thread) => thread.state !== "needs_you").length;
    if (threadCount > 0) {
      links.push({
        id: "threads",
        label: "Threads",
        count: value.stats.threads > 0 ? value.stats.threads : value.threads.length,
      });
    }
    const hasDiscussion = value.description.trim() !== "" || value.stream.length > 0;
    if (hasDiscussion) {
      links.push({
        id: "discussion",
        label: "Discussion",
        count: value.stream.length > 0 ? value.stream.length : null,
      });
    }
    if (row.reviewers.length > 0) {
      links.push({ id: "reviewers", label: "Reviewers", count: row.reviewers.length });
    }
    if (value.checks.length > 0) {
      links.push({
        id: "checks",
        label: "Checks",
        count: row.checks.total > 0 ? row.checks.total : value.checks.length,
      });
    }
    if (options.getTimelineCount() > 0) {
      links.push({ id: "timeline", label: "Timeline", count: null });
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

  function updateActiveSection(): void {
    if (programmaticScroll) {
      scheduleScrollSettle(150);
      return;
    }
    const container = options.getContainer();
    if (container === null) {
      activeSection.value = null;
      return;
    }
    const sections = Array.from(
      container.querySelectorAll<HTMLElement>("[data-jump-section]"),
    );
    if (sections.length === 0) {
      activeSection.value = null;
      return;
    }
    const containerRect = container.getBoundingClientRect();
    let bestId = sections[0]?.dataset.jumpSection ?? null;
    let bestVisible = -1;
    for (const section of sections) {
      const rect = section.getBoundingClientRect();
      const visible =
        Math.min(rect.bottom, containerRect.bottom) - Math.max(rect.top, containerRect.top);
      if (visible > bestVisible + 0.5) {
        bestVisible = visible;
        bestId = section.dataset.jumpSection ?? bestId;
      }
    }
    activeSection.value = bestId;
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
    if (typeof container.scrollTo === "function") {
      container.scrollTo({
        top: clamped,
        behavior: prefersReducedMotion() ? "auto" : "smooth",
      });
    } else {
      container.scrollTop = clamped;
    }
  }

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
    programmaticScroll = true;
    scheduleScrollSettle(500);
  }

  function cancelProgrammaticScroll(): void {
    if (!programmaticScroll) return;
    programmaticScroll = false;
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
    scrollToSection,
    scrollToOffset: scrollContainerTo,
    jumpHeight,
    cancelProgrammaticScroll,
    stop,
  };
}
