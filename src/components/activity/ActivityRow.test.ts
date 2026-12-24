import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { ActivityItem } from "@/api/types";
import AskMark from "@/components/ui/AskMark.vue";
import { makeTestAsk } from "@/lib/testFixtures";
import ActivityRow from "./ActivityRow.vue";

function item(overrides: Partial<ActivityItem> = {}): ActivityItem {
  return {
    pull_request: { account_id: 1, id: "PR_1" },
    owner: "acme",
    repo: "web",
    number: 482,
    title: "Cache GraphQL answers",
    base_branch: "main",
    ask: makeTestAsk({ key: "reply:0", at: 950_000 }),
    state: "seen",
    ...overrides,
  };
}

describe("ActivityRow", () => {
  it("shows the ask time, the pull request and its own state on a single entry", () => {
    const wrapper = mount(ActivityRow, {
      props: { item: item(), now: 1_000_000 },
    });
    expect(wrapper.get("time").attributes("datetime")).toBe(
      new Date(950_000 * 1000).toISOString(),
    );
    expect(wrapper.find(".item__pr").exists()).toBe(true);
    expect(wrapper.text()).toContain("acme/web");
    expect(wrapper.text()).toContain("#482");
    expect(wrapper.classes()).not.toContain("item--in-run");
    expect(wrapper.attributes("aria-label")).toContain("Seen");
  });

  it("leaves the pull request line off before the end of a run", () => {
    const wrapper = mount(ActivityRow, {
      props: {
        item: item(),
        now: 1_000_000,
        firstInRun: true,
        lastInRun: false,
      },
    });
    expect(wrapper.find(".item__pr").exists()).toBe(false);
    expect(wrapper.classes()).toContain("item--in-run");
    expect(wrapper.classes()).toContain("item--run-first");
    expect(wrapper.classes()).not.toContain("item--run-last");
  });

  it("renders code spans in the title and keeps the aria-label plain", () => {
    const wrapper = mount(ActivityRow, {
      props: {
        item: item({ title: "Fix `parseConfig` for empty files" }),
        now: 1_000_000,
      },
    });
    const pullRequest = wrapper.get(".item__pr");
    expect(pullRequest.text()).toContain("Fix parseConfig for empty files");
    expect(pullRequest.get("code").text()).toBe("parseConfig");
    expect(wrapper.attributes("aria-label")).toContain(
      "Fix parseConfig for empty files",
    );
  });

  it("puts the over label on the entry's own line before the time", () => {
    const wrapper = mount(ActivityRow, {
      props: { item: item({ state: "over" }), now: 1_000_000 },
    });
    expect(wrapper.find(".item__pr .item__over").exists()).toBe(false);
    const over = wrapper.get(".item__line .item__over");
    const html = wrapper.html();
    expect(html.indexOf("No longer needs you")).toBeLessThan(html.indexOf("<time"));
    expect(over.text()).toContain("No longer needs you");
    expect(wrapper.attributes("aria-label")).toContain("No longer needs you");
  });

  it("shows the new, seen and over asks with the ask mark", () => {
    const fresh = mount(ActivityRow, {
      props: { item: item({ state: "new" }), now: 1_000_000 },
    });
    const seen = mount(ActivityRow, {
      props: { item: item({ state: "seen" }), now: 1_000_000 },
    });
    const over = mount(ActivityRow, {
      props: { item: item({ state: "over" }), now: 1_000_000 },
    });
    expect(fresh.findComponent(AskMark).props()).toMatchObject({ look: "new", size: 18 });
    expect(seen.findComponent(AskMark).props("look")).toBe("seen");
    expect(over.findComponent(AskMark).props("look")).toBe("over");
    expect(fresh.classes()).not.toContain("item--danger");
    expect(fresh.classes()).not.toContain("item--ok");
  });

  it("writes the pull request number in the normal font", () => {
    const wrapper = mount(ActivityRow, {
      props: { item: item(), now: 1_000_000 },
    });
    expect(wrapper.get(".item__number").text()).toBe("#482");
    expect(wrapper.find(".mono").exists()).toBe(false);
  });

  it("names the base branch in a conflict and an out of date ask", () => {
    const conflicts = mount(ActivityRow, {
      props: {
        item: item({
          base_branch: "release",
          ask: makeTestAsk({ key: "conflict", kind: "conflicts", at: 950_000 }),
        }),
        now: 1_000_000,
      },
    });
    expect(conflicts.text()).toContain("Conflicts with release");
    const behind = mount(ActivityRow, {
      props: {
        item: item({
          base_branch: "main",
          ask: makeTestAsk({ key: "behind", kind: "behind", at: 950_000 }),
        }),
        now: 1_000_000,
      },
    });
    expect(behind.text()).toContain("Out of date with main");
  });
});
