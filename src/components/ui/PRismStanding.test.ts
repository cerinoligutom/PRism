import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { DAY, HOUR } from "@/lib/format";
import { standing } from "@/lib/signals";
import { makeTestAsk, makeTestRow } from "@/lib/testFixtures";
import { standingTip } from "@/lib/tips";
import { tooltipOf } from "@/testing/tooltips";
import PRismStanding from "./PRismStanding.vue";

const NOW = 1_000_000;

function mountStanding(row: Parameters<typeof makeTestRow>[0], props: { size?: "row" | "pane"; active?: boolean; tipSide?: "top" | "left" } = {}) {
  return mount(PRismStanding, { props: { standing: standing(makeTestRow(row), NOW), now: NOW, ...props } });
}

describe("PRismStanding", () => {
  it("shows the word and the time, and reads the sentence to screen readers", () => {
    const wrapper = mountStanding({ status: "changes_requested", status_since: NOW - 4 * HOUR });
    expect(wrapper.findAll('[aria-hidden="true"]').map((part) => part.text())).toEqual(["Changes requested", "4h"]);
    expect(wrapper.get(".sr-only").text()).toBe("Changes requested for 4h");
    expect(wrapper.get(".standing").classes()).toContain("tone--stop");
  });

  it("adds what an approved one is missing", () => {
    const wrapper = mountStanding({
      status: "approved",
      status_since: NOW - 2 * DAY,
      checks: { state: "running", total: 14, passed: 8, failed: 0, running: 6 },
    });
    expect(wrapper.get(".sr-only").text()).toBe("Approved for 2d, but the checks are still running");
  });

  it("leaves out the time when it isn't known", () => {
    const wrapper = mountStanding({ status: "in_review", has_conflicts: true, base_branch: "main" });
    expect(wrapper.find(".standing__time").exists()).toBe(false);
    expect(wrapper.get(".sr-only").text()).toBe("Conflicts with main");
  });

  it("fills only the one that's ready to merge", () => {
    const ready = mountStanding({ status: "approved", asks: [makeTestAsk({ kind: "ready", at: NOW - HOUR })] });
    const approved = mountStanding({ status: "approved" });
    expect(ready.get(".standing").classes()).toContain("standing--solid");
    expect(approved.get(".standing").classes()).not.toContain("standing--solid");
  });

  it("explains itself in its tooltip", () => {
    const row = makeTestRow({ status: "changes_requested", status_since: NOW - 4 * HOUR });
    const wrapper = mount(PRismStanding, {
      props: { standing: standing(row, NOW), now: NOW, active: true },
    });
    expect(tooltipOf(wrapper, ".standing")).toMatchObject({ ...standingTip(standing(row, NOW)) });
  });

  it.each([
    { tipSide: undefined, side: "top" },
    { tipSide: "left" as const, side: "left" },
  ])("puts its tooltip to the $side", ({ tipSide, side }) => {
    const wrapper = mountStanding({}, { active: true, tipSide });
    expect(tooltipOf(wrapper, ".standing").side).toBe(side);
  });

  it("has its tooltip only when active", () => {
    expect(mountStanding({}).findComponent(PRismTooltip).props("disabled")).toBe(true);
    expect(mountStanding({}, { active: true }).findComponent(PRismTooltip).props("disabled")).toBe(false);
  });
});
