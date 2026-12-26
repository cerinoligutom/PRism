import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";
import { createMemoryHistory, createRouter } from "vue-router";

import PRismLogo from "@/components/ui/PRismLogo.vue";
import {
  GUIDE_ASKS,
  GUIDE_ASK_BOXES,
  GUIDE_CHECKS,
  GUIDE_CHECKS_FOOT,
  GUIDE_CHECK_SKIPPED,
  GUIDE_NEW_SEEN_FOOT,
  GUIDE_OPENED_BOXES,
  GUIDE_PANE_STATS,
  GUIDE_PARTS,
  GUIDE_REVIEWERS,
  GUIDE_REVIEWER_EXTRAS,
  GUIDE_SECTIONS,
  GUIDE_SECTION_BOXES,
  GUIDE_STANDINGS,
  GUIDE_STATES,
  GUIDE_THREADS,
  GUIDE_THREADS_FOOT,
  GUIDE_THREADS_TOTAL,
  GUIDE_TONES,
  GUIDE_WAITING_BOX,
  GUIDE_WORK_BOXES,
  GUIDE_WORK_STATS,
  guideAskEntry,
  guideNewSeen,
  guideReviewerEntry,
} from "@/lib/guide";
import { sampleStandingRow } from "@/lib/guideSample";
import type { OsName } from "@/lib/platform";
import { SECTION_INFO, SECTION_ORDER } from "@/lib/sections";
import type { AskKind, ReviewerProgress } from "@/api/types";
import { standing } from "@/lib/signals";
import { WORK_STATS } from "@/lib/workStats";
import GuideView from "./GuideView.vue";

const platformMock = vi.hoisted(() => ({ os: "macos" as OsName }));

vi.mock("@/lib/platform", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/lib/platform")>();
  return {
    ...actual,
    detectOs: () => platformMock.os,
  };
});

function plain(text: string): string {
  return text.replaceAll("**", "");
}

function normalise(text: string): string {
  return text.replace(/\s+/g, " ");
}

async function setup(os: OsName = "macos") {
  platformMock.os = os;
  const pinia = createPinia();
  setActivePinia(pinia);
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/guide", component: GuideView },
      { path: "/settings/inbox", component: { template: "<div />" } },
    ],
  });
  await router.push("/guide");
  await router.isReady();
  const wrapper = mount(GuideView, {
    global: { plugins: [pinia, router] },
    attachTo: document.body,
  });
  await nextTick();
  return { wrapper, router };
}

describe("GuideView", () => {
  it("shows the page head, jump bar and every section heading", async () => {
    const { wrapper } = await setup();
    expect(wrapper.get("h1").text()).toBe("Guide");
    expect(wrapper.get(".page-head__summary").text()).toBe("How to read PRism");
    expect(wrapper.get(".jump").attributes("aria-label")).toBe("Guide");
    expect(wrapper.findAll(".jump a").map((link) => link.text())).toEqual(
      GUIDE_SECTIONS.map((section) => section.jump),
    );
    expect(wrapper.findAll(".guide h2").map((heading) => heading.text())).toEqual(
      GUIDE_SECTIONS.map((section) => section.heading),
    );
    for (const section of GUIDE_SECTIONS) {
      const element = wrapper.find(`#${section.id}`);
      expect(element.exists()).toBe(true);
      expect(element.attributes("data-jump-section")).toBe(section.id);
      expect(wrapper.text()).toContain(section.intro);
    }
    expect(wrapper.get(".jump a.on").text()).toBe("A row");
    wrapper.unmount();
  });

  it("shows a text for every kind of every map", async () => {
    const { wrapper } = await setup();
    const page = normalise(wrapper.text());
    for (const entry of Object.values(GUIDE_STATES)) {
      expect(page).toContain(plain(entry.text));
    }
    for (const text of Object.values(GUIDE_STANDINGS)) {
      expect(page).toContain(plain(text));
    }
    for (const kind of Object.keys(GUIDE_ASKS) as AskKind[]) {
      expect(page).toContain(plain(guideAskEntry(kind).text));
    }
    for (const box of GUIDE_ASK_BOXES) {
      expect(page).toContain(box.head);
      expect(page).toContain(box.foot);
    }
    for (const entry of Object.values(GUIDE_CHECKS)) {
      expect(page).toContain(plain(entry.text));
    }
    for (const entry of Object.values(GUIDE_THREADS)) {
      expect(page).toContain(plain(entry.text));
    }
    for (const kind of Object.keys(GUIDE_REVIEWERS) as ReviewerProgress[]) {
      expect(page).toContain(plain(guideReviewerEntry(kind).text));
    }
    expect(page).toContain(GUIDE_WAITING_BOX.head);
    expect(page).toContain(plain(GUIDE_WAITING_BOX.text));
    for (const tone of Object.values(GUIDE_TONES)) {
      expect(page).toContain(tone.name);
      expect(page).toContain(tone.text);
    }
    for (const text of Object.values(GUIDE_PANE_STATS)) {
      expect(page).toContain(text);
    }
    for (const part of Object.values(GUIDE_PARTS)) {
      expect(page).toContain(part.name);
      expect(page).toContain(plain(part.text));
    }
    for (const line of guideNewSeen(platformMock.os)) {
      expect(page).toContain(plain(line.text));
    }
    expect(page).toContain(GUIDE_NEW_SEEN_FOOT.text);
    expect(page).toContain(GUIDE_NEW_SEEN_FOOT.link);
    expect(page).toContain(GUIDE_THREADS_TOTAL.text);
    expect(page).toContain(GUIDE_THREADS_FOOT);
    expect(page).toContain(GUIDE_REVIEWER_EXTRAS.ring.text.replaceAll("**", ""));
    expect(page).toContain(GUIDE_REVIEWER_EXTRAS.team.text.replaceAll("**", ""));
    expect(page).toContain(GUIDE_REVIEWER_EXTRAS.count.text);
    expect(page).toContain(plain(GUIDE_CHECK_SKIPPED.text));
    expect(page).toContain(GUIDE_CHECKS_FOOT);
    expect(page).toContain(GUIDE_SECTION_BOXES.needsYou.head);
    expect(page).toContain(GUIDE_SECTION_BOXES.others.head);
    expect(page).toContain(GUIDE_SECTION_BOXES.others.foot);
    for (const section of SECTION_ORDER) {
      expect(page).toContain(SECTION_INFO[section].name);
      expect(page).toContain(SECTION_INFO[section].explanation);
    }
    expect(page).toContain(GUIDE_OPENED_BOXES.times.head);
    expect(page).toContain(GUIDE_OPENED_BOXES.times.foot);
    expect(page).toContain(GUIDE_OPENED_BOXES.counts.head);
    for (const box of GUIDE_WORK_BOXES) {
      expect(page).toContain(box.head);
      expect(page).toContain(box.foot);
      for (const id of box.stats) {
        expect(page).toContain(WORK_STATS[id].label);
        expect(page).toContain(GUIDE_WORK_STATS[id]);
      }
    }
    wrapper.unmount();
  });

  it("renders every standing label with the word standing() gives", async () => {
    const { wrapper } = await setup();
    const now = Math.floor(Date.now() / 1000);
    const lines = wrapper.findAll(".box__line");
    for (const kind of Object.keys(GUIDE_STANDINGS)) {
      const key = kind as keyof typeof GUIDE_STANDINGS;
      const word = standing(sampleStandingRow(key, now), now).word;
      const line = lines.find(
        (item) => item.get(".box__desc").text() === GUIDE_STANDINGS[key],
      );
      expect(line, GUIDE_STANDINGS[key]).toBeDefined();
      expect(line?.get("dt").text()).toContain(word);
    }
    wrapper.unmount();
  });

  it("links to the inbox and notification settings", async () => {
    const { wrapper } = await setup();
    const link = wrapper.get('a[href="/settings/inbox"]');
    expect(link.text()).toBe(GUIDE_NEW_SEEN_FOOT.link);
    wrapper.unmount();
  });

  it.each<OsName>(["macos", "windows", "linux"])(
    "shows the icon words, the logo and the count on %s",
    async (os) => {
      const { wrapper } = await setup(os);
      const page = normalise(wrapper.text());
      for (const line of guideNewSeen(os)) {
        expect(page).toContain(plain(line.text));
      }
      const iconLine = wrapper
        .findAll(".box__line")
        .find((line) => line.text().includes("shows the same number"));
      expect(iconLine).toBeDefined();
      expect(iconLine?.find(".new-icon svg").exists()).toBe(true);
      expect(iconLine?.get(".new-count").text()).toBe("4");
      expect(wrapper.findAllComponents(PRismLogo)).toHaveLength(1);
      wrapper.unmount();
    },
  );

  it("has the row sample with its explanations and makes it inert", async () => {
    const { wrapper } = await setup();
    expect(wrapper.get(".parts__row").attributes("inert")).toBeDefined();
    expect(wrapper.findAll(".parts__list li")).toHaveLength(Object.keys(GUIDE_PARTS).length);
    expect(wrapper.get(".parts").attributes("role")).toBe("img");
    wrapper.unmount();
  });
});
