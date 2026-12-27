import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";

import { keyLabel } from "@/lib/platform";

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
    expect(dialog?.textContent).toContain("F5");
    const labels = Array.from(dialog?.querySelectorAll(".shortcuts-dialog__label") ?? [])
      .map((label) => label.textContent ?? "");
    expect(labels).toEqual([
      "Next pull request",
      "Previous pull request",
      "Open the pull request",
      "Open on GitHub",
      "Open all in the group on GitHub",
      "Mark the conversation as done",
      "Archive or take out of the archive",
      "Undo",
      "Search or filter",
      "Open settings",
      "Leave the search or close the pull request",
      "Sync now",
      "Show this dialog",
    ]);
    const rows = Array.from(dialog?.querySelectorAll(".shortcuts-dialog__row") ?? []);
    const openOnGitHub = rows.find(
      (row) => row.querySelector(".shortcuts-dialog__label")?.textContent === "Open on GitHub",
    );
    const keys = Array.from(openOnGitHub?.querySelectorAll("kbd") ?? []).map(
      (kbd) => kbd.textContent ?? "",
    );
    expect(keys).toEqual(["o", keyLabel("Mod+click")]);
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
