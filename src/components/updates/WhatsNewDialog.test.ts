import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, describe, expect, it } from "vitest";

import WhatsNewDialog from "./WhatsNewDialog.vue";

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

describe("WhatsNewDialog", () => {
  afterEach(() => {
    document.body.innerHTML = "";
  });

  it("has a default Close button and shows release headings as dialog text", async () => {
    const pinia = createPinia();
    setActivePinia(pinia);
    const wrapper = mount(WhatsNewDialog, {
      global: { plugins: [pinia] },
      props: {
        open: true,
        title: "What's new",
        html: "<h2>v2.1.0 - 24 December 2026</h2><h3>Added</h3><p>Faster sync.</p>",
      },
      attachTo: document.body,
    });
    await nextTick();
    await settle();
    const close = document.body.querySelector<HTMLButtonElement>(".dialog__foot button");
    expect(close?.textContent?.trim()).toBe("Close");
    expect(close?.classList.contains("btn-primary")).toBe(false);
    expect(document.body.textContent).toContain("Faster sync.");
    expect(document.body.textContent).toContain("v2.1.0 - 24 December 2026");
    wrapper.unmount();
  });
});
