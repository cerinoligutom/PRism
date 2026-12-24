import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import { makeTestRow } from "@/lib/testFixtures";
import PaneIdentity from "./PaneIdentity.vue";

describe("PaneIdentity", () => {
  it("renders code spans in the title", () => {
    const wrapper = mount(PaneIdentity, {
      props: {
        row: makeTestRow({ title: "Fix `parseConfig` for empty files" }),
        now: 1_000_000,
      },
    });
    const title = wrapper.get(".detail__title");
    expect(title.text()).toBe("Fix parseConfig for empty files");
    expect(title.get("code").text()).toBe("parseConfig");
  });
});
