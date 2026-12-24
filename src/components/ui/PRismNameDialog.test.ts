import { nextTick } from "vue";
import { mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";

import PRismNameDialog from "./PRismNameDialog.vue";

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

function bodyButton(text: string): HTMLButtonElement {
  const found = Array.from(document.body.querySelectorAll("button")).find(
    (button) => button.textContent?.trim() === text,
  );
  if (found === undefined) throw new Error(`no button ${text}`);
  return found;
}

function bodyInput(): HTMLInputElement {
  const found = document.body.querySelector("input");
  if (!(found instanceof HTMLInputElement)) throw new Error("no input");
  return found;
}

async function openDialog(
  props: Partial<InstanceType<typeof PRismNameDialog>["$props"]> = {},
): Promise<VueWrapper> {
  const wrapper = mount(PRismNameDialog, {
    props: {
      open: true,
      title: "Save as view",
      confirmLabel: "Save",
      initialName: "Authored by me",
      check: (name: string) => (name === "" ? "Give the view a name." : ""),
      ...props,
    },
    attachTo: document.body,
  });
  await nextTick();
  await settle();
  return wrapper;
}

describe("PRismNameDialog", () => {
  let wrapper: VueWrapper | null = null;

  afterEach(() => {
    wrapper?.unmount();
    wrapper = null;
    document.body.innerHTML = "";
  });

  it("starts with the suggested name and submits a trimmed name", async () => {
    wrapper = await openDialog();
    const dialog = document.body.querySelector('[role="dialog"]');
    expect(dialog?.textContent).toContain("Save as view");
    const input = bodyInput();
    expect(input.value).toBe("Authored by me");
    input.value = "  My view  ";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    await nextTick();
    bodyButton("Save").click();
    await nextTick();
    expect(wrapper.emitted("submit")?.[0]).toEqual(["My view"]);
    expect(wrapper.emitted("update:open")?.at(-1)).toEqual([false]);
  });

  it("focuses and selects the suggested name when it opens", async () => {
    wrapper = await openDialog();
    const input = bodyInput();
    expect(document.activeElement).toBe(input);
    expect(input.selectionStart).toBe(0);
    expect(input.selectionEnd).toBe("Authored by me".length);
  });

  it("does not submit an empty name and shows a hint", async () => {
    wrapper = await openDialog({ initialName: "" });
    bodyButton("Save").click();
    await nextTick();
    expect(wrapper.emitted("submit")).toBeUndefined();
    expect(document.body.querySelector('[role="alert"]')?.textContent).toContain(
      "Give the view a name.",
    );
  });

  it("submits an empty name when that's allowed", async () => {
    wrapper = await openDialog({
      initialName: "Work",
      check: undefined,
      help: "Without a name PRism shows the login",
    });
    expect(document.body.querySelector('[role="dialog"]')?.textContent).toContain(
      "Without a name PRism shows the login",
    );
    const input = bodyInput();
    input.value = " ";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    await nextTick();
    bodyButton("Save").click();
    await nextTick();
    expect(wrapper.emitted("submit")?.[0]).toEqual([""]);
  });

  it("submits when Enter is pressed in the field", async () => {
    wrapper = await openDialog({ initialName: "Quick" });
    const input = bodyInput();
    input.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true }),
    );
    await nextTick();
    expect(wrapper.emitted("submit")?.[0]).toEqual(["Quick"]);
  });

  it("submits once when somebody clicks again while it closes", async () => {
    wrapper = await openDialog();
    const save = bodyButton("Save");
    save.click();
    await wrapper.setProps({ open: false });
    save.click();
    expect(wrapper.emitted("submit")).toHaveLength(1);
  });

  it("closes from Cancel without submitting", async () => {
    wrapper = await openDialog();
    bodyButton("Cancel").click();
    await nextTick();
    expect(wrapper.emitted("submit")).toBeUndefined();
    expect(wrapper.emitted("update:open")?.at(-1)).toEqual([false]);
  });

  it("closes on Escape", async () => {
    wrapper = await openDialog();
    window.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true }),
    );
    await nextTick();
    expect(wrapper.emitted("submit")).toBeUndefined();
    expect(wrapper.emitted("update:open")?.at(-1)).toEqual([false]);
  });
});
