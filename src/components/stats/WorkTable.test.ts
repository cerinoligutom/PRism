import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { Person, WorkPerson, WorkRepository, WorkStats } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import WorkTable from "./WorkTable.vue";

function stats(
  overrides: Partial<Pick<WorkStats, "repositories" | "people">> = {},
): WorkStats {
  return {
    now: {
      opened: 0,
      merged: 0,
      closed: 0,
      additions: 0,
      deletions: 0,
      merged_after_review: 0,
      merged_first_try: 0,
      merge_seconds: null,
      first_review_seconds: null,
      reviewed: 0,
      approved: 0,
      changes_requested: 0,
      commented: 0,
      code_comments: 0,
      answer_seconds: null,
    },
    before: {
      opened: 0,
      merged: 0,
      closed: 0,
      additions: 0,
      deletions: 0,
      merged_after_review: 0,
      merged_first_try: 0,
      merge_seconds: null,
      first_review_seconds: null,
      reviewed: 0,
      approved: 0,
      changes_requested: 0,
      commented: 0,
      code_comments: 0,
      answer_seconds: null,
    },
    parts: [],
    repositories: [],
    people: [],
    merged: [],
    reviewed: [],
    ...overrides,
  };
}

const REPOSITORIES: WorkRepository[] = [
  { owner: "acme", name: "web", merged: 11, reviewed: 14, merge_seconds: 93_600 },
  { owner: "acme", name: "api", merged: 9, reviewed: 17, merge_seconds: 118_800 },
  { owner: "acme", name: "dashboard", merged: 3, reviewed: 8, merge_seconds: 21_600 },
  { owner: "acme", name: "docs", merged: 0, reviewed: 2, merge_seconds: null },
];

function person(login: string): Person {
  return { login, avatar_url: null, is_bot: false };
}

const PEOPLE: WorkPerson[] = [
  { person: person("ada"), reviewed_yours: 9, you_reviewed: 12 },
  { person: person("chi"), reviewed_yours: 8, you_reviewed: 6 },
  { person: person("ben-okafor"), reviewed_yours: 6, you_reviewed: 9 },
];

describe("WorkTable", () => {
  it("shows repositories with shares of the highest number and a dash without a time", () => {
    const wrapper = mount(WorkTable, {
      props: { kind: "repositories", stats: stats({ repositories: REPOSITORIES }) },
    });
    expect(wrapper.get(".stats-table__head").text()).toBe("Repositories");
    expect(wrapper.findAll("thead th").map((th) => th.text())).toEqual([
      "Repository",
      "Merged",
      "Reviewed",
      "Time to merge",
    ]);
    expect(wrapper.findAll("thead th")[3]?.classes()).toContain("stats-table__right");
    expect(wrapper.get("table").attributes("style")).toContain("--digits: 2");
    const rows = wrapper.findAll("tbody tr");
    expect(rows).toHaveLength(4);
    expect(rows[0]?.text()).toContain("acme/web");
    expect(rows[0]?.text()).toContain("1d 2h");
    expect(rows[0]?.get(".stats-table__measure").attributes("style")).toContain(
      "--share: 0.6470588235294118",
    );
    expect(rows[0]?.findAll(".stats-table__bar")).toHaveLength(2);
    expect(rows[3]?.find(".stats-table__measure--none").exists()).toBe(true);
    expect(rows[3]?.findAll(".stats-table__measure")[0]?.find(".stats-table__bar").exists()).toBe(
      false,
    );
    expect(rows[3]?.findAll(".stats-table__bar")).toHaveLength(1);
    expect(rows[3]?.get(".stats-table__duration").text()).toBe("-");
    expect(rows[0]?.get(".stats-table__name").classes()).toContain("stats-table__name");
  });

  it("shows people with avatars and their two counts", () => {
    const wrapper = mount(WorkTable, {
      props: { kind: "people", stats: stats({ people: PEOPLE }) },
    });
    expect(wrapper.get(".stats-table__head").text()).toBe("People");
    expect(wrapper.findAll("thead th").map((th) => th.text())).toEqual([
      "Person",
      "Reviewed yours",
      "You reviewed",
    ]);
    const rows = wrapper.findAll("tbody tr");
    expect(rows).toHaveLength(3);
    const avatar = rows[0]?.getComponent(PRismAvatar);
    expect(avatar?.props("login")).toBe("ada");
    expect(avatar?.props("size")).toBe("sm");
    expect(rows[0]?.text()).toContain("ada");
    expect(rows[0]?.get(".stats-table__measure").attributes("style")).toContain("--share: 0.75");
    expect(rows[1]?.findAll(".stats-table__measure")[1]?.attributes("style")).toContain(
      "--share: 0.5",
    );
  });

  it("says when a table is empty", () => {
    const repositories = mount(WorkTable, {
      props: { kind: "repositories", stats: stats() },
    });
    expect(repositories.find("table").exists()).toBe(true);
    expect(repositories.get(".stats-table__empty").text()).toBe("Nothing in this time");
    const people = mount(WorkTable, {
      props: { kind: "people", stats: stats() },
    });
    expect(people.get(".stats-table__empty").text()).toBe(
      "Nobody else was involved in this time",
    );
  });

  it("makes the number column as wide as the widest formatted number", () => {
    const wrapper = mount(WorkTable, {
      props: {
        kind: "repositories",
        stats: stats({
          repositories: [
            { owner: "acme", name: "web", merged: 1234, reviewed: 5, merge_seconds: null },
          ],
        }),
      },
    });
    expect(wrapper.get("table").attributes("style")).toContain("--digits: 5");
    expect(wrapper.get(".stats-table__number").text()).toBe("1,234");
  });

  it("shows 8 more and then fewer", async () => {
    const many: WorkRepository[] = Array.from({ length: 15 }, (_, index) => ({
      owner: "acme",
      name: `project-${index}`,
      merged: index,
      reviewed: index + 1,
      merge_seconds: 3600,
    }));
    const wrapper = mount(WorkTable, {
      props: { kind: "repositories", stats: stats({ repositories: many }) },
    });
    expect(wrapper.findAll("tbody tr")).toHaveLength(6);
    const labels = () => wrapper.findAll(".stats-table__footer button").map((b) => b.text());
    expect(labels()).toEqual(["Show 8 more"]);
    await wrapper.get(".stats-table__footer button").trigger("click");
    expect(wrapper.findAll("tbody tr")).toHaveLength(14);
    expect(labels()).toEqual(["Show 1 more", "Show fewer"]);
    await wrapper.findAll(".stats-table__footer button")[0]?.trigger("click");
    expect(wrapper.findAll("tbody tr")).toHaveLength(15);
    expect(labels()).toEqual(["Show fewer"]);
    await wrapper.get(".stats-table__footer button").trigger("click");
    expect(wrapper.findAll("tbody tr")).toHaveLength(6);
    expect(labels()).toEqual(["Show 8 more"]);
  });
});
