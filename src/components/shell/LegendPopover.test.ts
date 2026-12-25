import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createMemoryHistory, createRouter } from "vue-router";
import { beforeEach, describe, expect, it } from "vitest";

import {
  GUIDE_ASK_BOXES,
  GUIDE_CHECKS,
  GUIDE_REVIEWERS,
  GUIDE_REVIEWER_EXTRAS,
  GUIDE_REVIEWER_ORDER,
  GUIDE_STATES,
  GUIDE_STATE_ORDER,
  GUIDE_THREADS,
  GUIDE_THREAD_ORDER,
  guideAskEntry,
  guideReviewerEntry,
  plainGuideText,
} from "@/lib/guide";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import LegendPopover from "./LegendPopover.vue";

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

async function openLegend() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: { template: "<div />" } },
      { path: "/guide", component: { template: "<div />" } },
    ],
  });
  await router.push("/?pr=1:PR_1");
  await router.isReady();
  const wrapper = mount(LegendPopover, {
    global: { plugins: [router] },
    attachTo: document.body,
  });
  await wrapper.get('button[aria-label="What the icons mean"]').trigger("click");
  await nextTick();
  await settle();
  return { wrapper, router };
}

describe("LegendPopover", () => {
  beforeEach(() => {
    document.body.innerHTML = "";
  });

  it("opens a large popover with every group", async () => {
    const { wrapper } = await openLegend();
    const content = document.body.querySelector(".prism-popover__content");
    expect(content).not.toBeNull();
    expect(content?.classList.contains("prism-popover__content--lg")).toBe(true);
    const headings = Array.from(document.body.querySelectorAll(".legend h3")).map(
      (heading) => heading.textContent,
    );
    expect(headings).toEqual(["State", "What it asks of you", "Threads", "Reviewers", "Checks"]);
    expect(document.body.querySelectorAll(".legend__item")).toHaveLength(28);
    wrapper.unmount();
  });

  it("shows every short name from the maps, plus You for the ring", async () => {
    const { wrapper } = await openLegend();
    const text = document.body.textContent ?? "";
    for (const kind of GUIDE_STATE_ORDER) expect(text).toContain(GUIDE_STATES[kind].short);
    for (const box of GUIDE_ASK_BOXES) {
      for (const kind of box.kinds) expect(text).toContain(guideAskEntry(kind).short);
    }
    for (const kind of GUIDE_THREAD_ORDER) expect(text).toContain(GUIDE_THREADS[kind].short);
    for (const kind of GUIDE_REVIEWER_ORDER) {
      if ("like" in GUIDE_REVIEWERS[kind]) continue;
      expect(text).toContain(guideReviewerEntry(kind).short);
    }
    for (const kind of ["passed", "running", "failed"] as const) {
      expect(text).toContain(GUIDE_CHECKS[kind].short);
    }
    const reviewerItems = Array.from(document.body.querySelectorAll(".legend__item")).filter(
      (item) => item.textContent?.trim().endsWith("You"),
    );
    expect(reviewerItems).toHaveLength(1);
    wrapper.unmount();
  });

  it("explains every entry with the guide's text", async () => {
    const { wrapper } = await openLegend();
    const tips = wrapper
      .findAllComponents(PRismTooltip)
      .filter((tip) => tip.find(".legend__item").exists())
      .map((tip) => tip.props("text"));
    const texts = [
      ...GUIDE_STATE_ORDER.map((kind) => GUIDE_STATES[kind].text),
      ...GUIDE_ASK_BOXES.flatMap((box) => box.kinds).map((kind) => guideAskEntry(kind).text),
      ...GUIDE_THREAD_ORDER.map((kind) => GUIDE_THREADS[kind].text),
      ...GUIDE_REVIEWER_ORDER.filter((kind) => kind !== "dismissed").map(
        (kind) => guideReviewerEntry(kind).text,
      ),
      GUIDE_REVIEWER_EXTRAS.ring.text,
      ...(["passed", "running", "failed"] as const).map((kind) => GUIDE_CHECKS[kind].text),
    ];
    expect(tips).toEqual(texts.map(plainGuideText));
    expect(tips).toHaveLength(document.body.querySelectorAll(".legend__item").length);
    wrapper.unmount();
  });

  it("has the foot text and the link to the guide", async () => {
    const { wrapper, router } = await openLegend();
    const foot = document.body.querySelector(".legend__foot");
    expect(foot?.textContent?.replace(/\s+/g, " ").trim()).toContain(
      "Filled is new, outlined you've seen.",
    );
    const link = foot?.querySelector<HTMLAnchorElement>('a[href="/guide"]');
    expect(link?.textContent?.trim()).toBe("Open the guide");
    link?.click();
    await settle();
    expect(router.currentRoute.value.path).toBe("/guide");
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    wrapper.unmount();
  });
});
