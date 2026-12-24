import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { Row } from "@/api/types";
import { makeTestRow } from "@/lib/testFixtures";
import { standing } from "@/lib/signals";
import RowSignals from "./RowSignals.vue";

const NOW = 1_000_000;
const DAY = 86_400;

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

function mountSignals(row: Row, archived = false) {
  return mount(RowSignals, {
    props: { row, now: NOW, state: standing(row, NOW), archived },
  });
}

describe("RowSignals", () => {
  it("keeps the four signal slots in order with their labels and status", () => {
    const wrapper = mountSignals(sampleRow());
    expect(wrapper.findAll(".row__signals > *")).toHaveLength(4);
    expect(wrapper.get(".status b").text()).toBe("Changes requested");
    expect(wrapper.get(".status__time").text()).toBe("for 4h");
    const labels = wrapper
      .findAll('[role="img"]')
      .map((item) => item.attributes("aria-label"));
    expect(labels).toContain("Threads: 2 need you, 3 open, 7 resolved");
    expect(labels).toContain("All 12 checks passed");
  });

  it("marks an archived status with the archived time and class", () => {
    const row = sampleRow({
      state: "merged",
      status: "merged",
      archived_at: NOW - 2 * DAY,
    });
    const wrapper = mountSignals(row, true);
    expect(wrapper.get(".status").classes()).toContain("status--archived");
    expect(wrapper.get(".status b").text()).toBe("Merged");
    expect(wrapper.get(".status__time").text()).toBe("archived 2d ago");
  });
});
