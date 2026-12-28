import { flushPromises, mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import ThemeChoice from "./ThemeChoice.vue";

let choice: ReturnType<typeof mount> | undefined;

function mountChoice(): ReturnType<typeof mount> {
  choice = mount(ThemeChoice, { attachTo: document.body });
  return choice;
}

describe("ThemeChoice", () => {
  beforeEach(() => {
    window.localStorage.clear();
    document.body.innerHTML = "";
    delete document.documentElement.dataset.theme;
  });

  afterEach(() => {
    choice?.unmount();
    choice = undefined;
    document.body.innerHTML = "";
    delete document.documentElement.dataset.theme;
    window.localStorage.clear();
  });

  it("chooses and picks when a word is clicked", async () => {
    const view = mountChoice();
    await view.findAll(".choice__option")[1]?.find(".choice__word").trigger("click");
    await flushPromises();
    expect(document.documentElement.dataset.theme).toBe("light");
    expect(view.emitted("pick")).toHaveLength(1);
  });

  it("picks when the chosen word is clicked too", async () => {
    const view = mountChoice();
    await view.findAll(".choice__option")[0]?.find(".choice__word").trigger("click");
    expect(view.emitted("pick")).toHaveLength(1);
  });

  it("chooses without picking when only the radio changes", async () => {
    const view = mountChoice();
    await view.findAll(".choice__radio")[2]?.trigger("change");
    await flushPromises();
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(view.emitted("pick")).toBeUndefined();
  });
});
