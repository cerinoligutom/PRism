import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { Row } from "@/api/types";
import { makeTestRow } from "@/lib/testFixtures";
import RowSignals from "./RowSignals.vue";

const NOW = 1_000_000;

function sampleRow(overrides: Partial<Row> = {}): Row {
  return makeTestRow({
    owner: "acme",
    repo: "web",
    number: 482,
    status: "changes_requested",
    status_since: NOW - 4 * 3600,
    threads: { needs_you: 2, open: 3, resolved: 7 },
    checks: { state: "passed", total: 12, passed: 12, failed: 0, running: 0 },
    ...overrides,
  });
}

function mountSignals(row: Row) {
  return mount(RowSignals, {
    props: { row, now: NOW },
  });
}

describe("RowSignals", () => {
  it("keeps the three signal slots in order with their labels", () => {
    const wrapper = mountSignals(sampleRow());
    expect(wrapper.findAll(".row__signals > *")).toHaveLength(3);
    expect(wrapper.find(".status").exists()).toBe(false);
    const labels = wrapper
      .findAll('[role="img"]')
      .map((item) => item.attributes("aria-label"));
    expect(labels).toContain("Threads: 2 need you, 3 open, 7 resolved");
    expect(labels).toContain("All 12 checks passed");
  });

  it("shows done out of all for every signal", () => {
    const wrapper = mountSignals(sampleRow());
    expect(wrapper.findAll(".count").map((item) => item.text())).toEqual([
      "7/12",
      "0/1",
      "12/12",
    ]);
  });
});
