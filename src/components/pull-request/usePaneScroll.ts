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
    if (isAtBottom(container)) {
      activeSection.value = links[links.length - 1]?.id ?? null;
      return;
    }
    const bottom = barBottom(container);
    const sections = Array.from(
      container.querySelectorAll<HTMLElement>("[data-jump-section]"),
    );
    let chosen: string | null = null;
    for (const link of links) {
      const section = sections.find((el) => el.dataset.jumpSection === link.id);
      if (section === undefined) continue;
      const rect = section.getBoundingClientRect();
      if (rect.top < bottom || (rect.top === bottom && rect.height > 0)) chosen = link.id;
    }
    activeSection.value = chosen ?? links[0]?.id ?? null;
  }

  function updateActiveSection(): void {
    if (programmaticScroll) {
      scheduleScrollSettle(150);
      return;
    }
    if (pinnedSection !== null) {
      activeSection.value = pinnedSection;
      return;
    }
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
