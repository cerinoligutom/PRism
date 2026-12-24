import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import WaitingSign from "./WaitingSign.vue";

describe("WaitingSign", () => {
  it("shows the hourglass hidden from screen readers", () => {
    const wrapper = mount(WaitingSign);
    const sign = wrapper.get(".waiting-sign");
    expect(sign.attributes("aria-hidden")).toBe("true");
    expect(sign.find("svg").exists()).toBe(true);
  });
});
