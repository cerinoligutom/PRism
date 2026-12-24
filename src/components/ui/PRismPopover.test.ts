import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismPopover from "./PRismPopover.vue";

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

async function openPopover(size?: "md" | "lg") {
  const wrapper = mount(PRismPopover, {
    props: size === undefined ? {} : { size },
    slots: {
      default: '<span>Open</span>',
      content: "<p>Inside</p>",
    },
    attachTo: document.body,
  });
  await wrapper.get("button").trigger("click");
  await nextTick();
  await settle();
  return wrapper;
}

describe("PRismPopover", () => {
  it("keeps its md width without a size", async () => {
    const wrapper = await openPopover();
    const content = document.body.querySelector(".prism-popover__content");
    expect(content).not.toBeNull();
    expect(content?.classList.contains("prism-popover__content--lg")).toBe(false);
    wrapper.unmount();
  });

  it("marks lg so it can grow up to 560px or the window less 32px", async () => {
    const wrapper = await openPopover("lg");
    const content = document.body.querySelector(".prism-popover__content");
    expect(content?.classList.contains("prism-popover__content--lg")).toBe(true);
    wrapper.unmount();
  });
});
