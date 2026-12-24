import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";

import KeyboardShortcutsDialog from "./KeyboardShortcutsDialog.vue";

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

describe("KeyboardShortcutsDialog", () => {
  let wrapper: ReturnType<typeof mount> | null = null;

  afterEach(() => {
    wrapper?.unmount();
    wrapper = null;
    document.body.innerHTML = "";
  });

  it("lists the shortcuts and closes from its button", async () => {
    wrapper = mount(KeyboardShortcutsDialog, {
      props: { open: true },
      attachTo: document.body,
    });
    await nextTick();
    await settle();
    const dialog = document.body.querySelector('[role="dialog"]');
    expect(dialog?.textContent).toContain("Keyboard shortcuts");
    const text = dialog?.textContent ?? "";
    for (const label of [
      "Next pull request",
      "Previous pull request",
      "Open the pull request",
      "Open on GitHub",
      "Open on Unravel",
      "Open all in the group on GitHub",
      "Open all in the group on Unravel",
      "Mark the first conversation as done",
      "Archive or take out of the archive",
      "Undo",
      "Search or filter",
      "Open settings",
      "Leave the search or close the pull request",
      "Sync now",
      "Show this dialog",
    ]) {
      expect(text).toContain(label);
    }
    expect(text).toContain("F5");
    const labels = Array.from(dialog?.querySelectorAll(".shortcuts-dialog__label") ?? [])
      .map((label) => label.textContent ?? "");
    expect(labels.indexOf("Undo")).toBe(
      labels.indexOf("Archive or take out of the archive") + 1,
    );
    expect(labels.indexOf("Open all in the group on GitHub")).toBe(
      labels.indexOf("Open on Unravel") + 1,
    );
    expect(labels.indexOf("Open all in the group on Unravel")).toBe(
      labels.indexOf("Open all in the group on GitHub") + 1,
    );
    const close = Array.from(document.body.querySelectorAll("button")).find(
      (button) => button.textContent?.trim() === "Close",
    );
    close?.click();
    await nextTick();
    expect(wrapper.emitted("update:open")?.at(-1)).toEqual([false]);
  });

  it("closes on Escape", async () => {
    wrapper = mount(KeyboardShortcutsDialog, {
      props: { open: true },
      attachTo: document.body,
    });
    await nextTick();
    await settle();
    window.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true }),
    );
    await nextTick();
    expect(wrapper.emitted("update:open")?.at(-1)).toEqual([false]);
  });
});
