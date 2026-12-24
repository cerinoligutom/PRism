import { nextTick } from "vue";
import { mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";

import PRismConfirmDialog from "./PRismConfirmDialog.vue";

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

function dialogButtons(): HTMLButtonElement[] {
  return Array.from(document.body.querySelectorAll<HTMLButtonElement>(".dialog__foot button"));
}

function confirmButton(): HTMLButtonElement {
  const found = dialogButtons()[1];
  if (found === undefined) throw new Error("no confirm button");
  return found;
}

const mounted: VueWrapper[] = [];

async function openDialog(
  props: Partial<InstanceType<typeof PRismConfirmDialog>["$props"]> = {},
): Promise<VueWrapper> {
  const wrapper = mount(PRismConfirmDialog, {
    props: {
      open: true,
      title: "Remove acme?",
      confirmLabel: "Remove",
      variant: "danger",
      ...props,
    },
    attachTo: document.body,
  });
  mounted.push(wrapper);
  await nextTick();
  await settle();
  return wrapper;
}

describe("PRismConfirmDialog", () => {
  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("shows the title and the Cancel and confirm buttons", async () => {
    const wrapper = await openDialog();
    expect(document.body.textContent).toContain("Remove acme?");
    expect(dialogButtons().map((button) => button.textContent?.trim())).toEqual([
      "Cancel",
      "Remove",
    ]);
    expect(document.body.querySelector('[role="alert"]')).toBeNull();
    expect(confirmButton().disabled).toBe(false);
    expect(document.activeElement?.textContent?.trim()).toBe("Cancel");
    confirmButton().click();
    await nextTick();
    expect(wrapper.emitted("confirm")).toHaveLength(1);
  });

  it("shows a danger callout with the error above the buttons", async () => {
    await openDialog({ error: "Couldn't reach GitHub. Try again." });
    const alert = document.body.querySelector<HTMLElement>('[role="alert"]');
    if (alert === null) throw new Error("no alert");
    expect(alert.textContent).toContain("Couldn't reach GitHub. Try again.");
    expect(alert.classList.contains("callout")).toBe(true);
    expect(alert.classList.contains("callout--danger")).toBe(true);
    const alertBox = alert.getBoundingClientRect();
    const footer = document.body.querySelector<HTMLElement>(".dialog__foot");
    if (footer === null) throw new Error("no footer");
    expect(alertBox.top).toBeLessThanOrEqual(footer.getBoundingClientRect().top);
  });

  it("stops the confirm button and marks it busy while it works", async () => {
    const wrapper = await openDialog({ busy: true });
    const confirm = confirmButton();
    expect(confirm.getAttribute("aria-disabled")).toBe("true");
    expect(confirm.getAttribute("aria-busy")).toBe("true");
    expect(dialogButtons()[0]?.disabled).toBe(false);
    confirm.click();
    await nextTick();
    expect(wrapper.emitted("confirm")).toBeUndefined();

    await wrapper.setProps({ busy: false });
    await nextTick();
    expect(confirmButton().hasAttribute("aria-disabled")).toBe(false);
    expect(confirmButton().hasAttribute("aria-busy")).toBe(false);
  });
});
