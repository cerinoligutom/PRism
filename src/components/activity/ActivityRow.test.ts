import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { ActivityItem } from "@/api/types";
import { makeTestAsk } from "@/lib/testFixtures";
import ActivityRow from "./ActivityRow.vue";

function item(overrides: Partial<ActivityItem> = {}): ActivityItem {
  return {
    pull_request: { account_id: 1, id: "PR_1" },
    owner: "acme",
    repo: "web",
    number: 482,
    title: "Cache GraphQL answers",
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
});
