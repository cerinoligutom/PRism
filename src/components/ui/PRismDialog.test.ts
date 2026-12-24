import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";

import PRismDialog from "./PRismDialog.vue";

const wrappers: Array<{ unmount: () => void }> = [];

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

async function openDialog(slot: string, description?: string, footer?: string) {
  const wrapper = mount(PRismDialog, {
    props: { open: true, title: "Rename" },
    slots: {
      default: slot,
      ...(description === undefined ? {} : { description }),
      ...(footer === undefined ? {} : { footer }),
    },
    attachTo: document.body,
  });
  wrappers.push(wrapper);
  await nextTick();
  await settle();
  return wrapper;
}

describe("PRismDialog", () => {
  afterEach(() => {
    while (wrappers.length > 0) wrappers.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("focuses and selects the first form field when it opens", async () => {
    await openDialog('<label>Name <input value="Old name" /></label>');
    const input = document.body.querySelector("input");
    if (!(input instanceof HTMLInputElement)) throw new Error("missing input");
    expect(document.activeElement).toBe(input);
    expect(input.selectionStart).toBe(0);
    expect(input.selectionEnd).toBe("Old name".length);
  });

  it("starts on the first button of the footer when there is no form field", async () => {
    await openDialog(
      "<p>Are you sure?</p>",
      undefined,
      '<button type="button">Cancel</button><button type="button" class="btn-primary">Remove</button>',
    );
    const cancel = Array.from(document.body.querySelectorAll(".dialog__foot button"))[0];
    expect(document.activeElement).toBe(cancel);
    expect(cancel?.textContent?.trim()).toBe("Cancel");
  });

  it("lets Reka choose the focus when there is neither a field nor a footer", async () => {
    await openDialog("<p>Are you sure?</p>");
    const close = document.body.querySelector('button[aria-label="Close"]');
    expect(document.activeElement).toBe(close);
  });

  it("closes from its Close icon button", async () => {
    const wrapper = await openDialog("<p>Are you sure?</p>");
    const close = document.body.querySelector<HTMLButtonElement>(
      '.dialog__head button[aria-label="Close"]',
    );
    close?.click();
    await nextTick();
    expect(wrapper.emitted("update:open")?.at(-1)).toEqual([false]);
  });

  it("is described by its description", async () => {
    await openDialog("<p>Are you sure?</p>", "It stays on GitHub.");
    const id = document.body.querySelector('[role="dialog"]')?.getAttribute("aria-describedby");
    expect(document.getElementById(id ?? "")?.textContent?.trim()).toBe("It stays on GitHub.");
  });

  it("doesn't repeat its title as the description when it has none", async () => {
    await openDialog("<p>Are you sure?</p>");
    const dialog = document.body.querySelector('[role="dialog"]');
    expect(dialog?.hasAttribute("aria-describedby")).toBe(false);
    expect(dialog?.textContent?.match(/Rename/g)).toHaveLength(1);
  });
});
