import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismCheckSign from "./PRismCheckSign.vue";

describe("PRismCheckSign", () => {
  it.each([
    ["passed", ".check-sign__tick"],
    ["failed", ".check-sign__cross"],
    ["running", ".check-sign__done"],
    ["none", ".check-sign__track"],
    ["skipped", ".check-sign__dash"],
  ] as const)("draws %s", (state, part) => {
    expect(mount(PRismCheckSign, { props: { state } }).find(part).exists()).toBe(true);
  });

  it("fills the ring as far as the checks are", () => {
    const half = mount(PRismCheckSign, { props: { state: "running", done: 7, total: 14 } });
    expect(half.get(".check-sign__done").attributes("stroke-dasharray")).toBe("18.85 37.70");
  });

  it("keeps the ring empty while none has started", () => {
    expect(mount(PRismCheckSign, { props: { state: "none" } }).find(".check-sign__done").exists()).toBe(false);
  });
});
