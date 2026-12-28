import { defineComponent, h, nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Row } from "@/api/types";
import { makeTestRow } from "@/lib/testFixtures";

vi.mock("@/api", async () => {
  const { backendMock } = await import("@/testing/backendMock");
  return { backend: backendMock };
});

import { useInboxStore } from "@/stores/inbox";
import PageWithPane from "./PageWithPane.vue";

const Pane = defineComponent({
  name: "PullRequestPane",
  props: ["pullRequest", "ask", "row"],
  render: () => h("aside", { class: "detail" }, "Detail"),
});

const ROW = makeTestRow({ key: { account_id: 1, id: "PR_1" } });

function mockWidth(width: number): void {
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue(
    new DOMRect(0, 0, width, 800),
  );
}

async function setup(
  path = "/?pr=1:PR_1",
  options: { inboxRows?: readonly Row[]; pageRows?: readonly Row[] } = {},
) {
  const pinia = createPinia();
  setActivePinia(pinia);
  useInboxStore().inbox = {
    revision: 1,
    rows: [...(options.inboxRows ?? [ROW])],
    new_count: 0,
  };
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: "/", component: Pane }],
  });
  await router.push(path);
  const wrapper = mount(PageWithPane, {
    props: options.pageRows === undefined ? {} : { rows: options.pageRows },
    slots: { default: '<div class="list">List</div>' },
    global: { plugins: [pinia, router], stubs: { PullRequestPane: Pane } },
  });
  await nextTick();
  return { wrapper, router };
}

describe("PageWithPane", () => {
  beforeEach(() => {
    window.localStorage.clear();
    mockWidth(1024);
  });

  afterEach(() => {
    window.localStorage.clear();
    document.documentElement.style.removeProperty("font-size");
    document.body.style.cursor = "";
    document.body.style.userSelect = "";
    vi.restoreAllMocks();
  });

  it("shows only the list when no pull request is open", async () => {
    const { wrapper } = await setup("/");
    expect(wrapper.find(".list").exists()).toBe(true);
    expect(wrapper.find(".detail").exists()).toBe(false);
    expect(wrapper.find(".page--split").exists()).toBe(false);
    expect(wrapper.find('[role="separator"]').exists()).toBe(false);
  });

  it("hands the open pull request to the pane, with its row from the inbox", async () => {
    const { wrapper } = await setup("/?pr=1:PR_1&ask=stream:C_1");
    expect(wrapper.getComponent(Pane).props()).toEqual({
      pullRequest: { account_id: 1, id: "PR_1" },
      ask: "stream:C_1",
      row: ROW,
    });
  });

  it("prefers the page rows over the inbox for the pane title", async () => {
    const pageRow = makeTestRow({ key: { account_id: 1, id: "PR_1" }, title: "Archived row" });
    const { wrapper } = await setup("/?pr=1:PR_1", {
      inboxRows: [],
      pageRows: [pageRow],
    });
    expect(wrapper.getComponent(Pane).props("row")).toEqual(pageRow);
  });

  it("opens a pull request that isn't in the inbox", async () => {
    const { wrapper } = await setup("/?pr=1:PR_9");
    expect(wrapper.getComponent(Pane).props("row")).toBeNull();
  });

  it("shows the pane and the divider", async () => {
    const { wrapper } = await setup();
    expect(wrapper.find(".page--split").exists()).toBe(true);
    expect(wrapper.find(".detail").exists()).toBe(true);
    const divider = wrapper.get('[role="separator"]');
    expect(divider.attributes("aria-orientation")).toBe("vertical");
    expect(divider.attributes("aria-label")).toBe("Resize the pull request");
    expect(Number(divider.attributes("aria-valuenow"))).toBeGreaterThan(0);
  });

  it("moves the divider with the arrow keys and remembers it", async () => {
    const { wrapper } = await setup();
    const divider = wrapper.get('[role="separator"]');
    const start = Number(divider.attributes("aria-valuenow"));
    await divider.trigger("keydown", { key: "ArrowRight" });
    expect(Number(divider.attributes("aria-valuenow"))).toBe(start + 16);
    await divider.trigger("keydown", { key: "ArrowLeft" });
    expect(Number(divider.attributes("aria-valuenow"))).toBe(start);
    await divider.trigger("keydown", { key: "ArrowLeft" });
    expect(Number(divider.attributes("aria-valuenow"))).toBe(start - 16);
    const stored = Number(window.localStorage.getItem("prism:pane-split"));
    expect(stored).toBeGreaterThan(0);

    const { wrapper: second } = await setup();
    expect(Number(second.get('[role="separator"]').attributes("aria-valuenow"))).toBe(
      start - 16,
    );
  });

  it("clamps the divider to the minimum sizes", async () => {
    const { wrapper } = await setup();
    const divider = wrapper.get('[role="separator"]');
    await divider.trigger("keydown", { key: "Home" });
    expect(Number(divider.attributes("aria-valuenow"))).toBe(380);
    await divider.trigger("keydown", { key: "End" });
    expect(Number(divider.attributes("aria-valuenow"))).toBe(
      Number(divider.attributes("aria-valuemax")),
    );
  });

  it("drags the divider with the pointer", async () => {
    const { wrapper, router } = await setup();
    const divider = wrapper.get('[role="separator"]');
    await divider.trigger("pointerdown", { button: 0, clientX: 400 });
    const move = new Event("pointermove");
    Object.defineProperty(move, "clientX", { value: 420 });
    window.dispatchEvent(move);
    await wrapper.vm.$nextTick();
    expect(Number(divider.attributes("aria-valuenow"))).toBe(420);
    window.dispatchEvent(new Event("pointerup"));
    expect(document.body.style.cursor).toBe("");
    await router.push("/");
    expect(wrapper.find('[role="separator"]').exists()).toBe(false);
  });

  it("measures in the default text size at Extra large", async () => {
    document.documentElement.style.fontSize = "20px";
    mockWidth(1600);
    const { wrapper } = await setup();
    const divider = wrapper.get('[role="separator"]');
    await divider.trigger("pointerdown", { button: 0, clientX: 500 });
    const move = new Event("pointermove");
    Object.defineProperty(move, "clientX", { value: 500 });
    window.dispatchEvent(move);
    await wrapper.vm.$nextTick();
    expect(Number(divider.attributes("aria-valuenow"))).toBe(400);
    expect(wrapper.get(".page").attributes("style")).toContain("--split-left: 25rem");
    window.dispatchEvent(new Event("pointerup"));
  });

  it.each([
    ["16px", 895, true],
    ["16px", 896, false],
    ["20px", 1119, true],
    ["20px", 1120, false],
  ])("at a %s root, %spx covers the list: %s", async (fontSize, width, covered) => {
    document.documentElement.style.fontSize = fontSize;
    mockWidth(width);
    const { wrapper } = await setup();
    expect(wrapper.get(".page").classes().includes("page--covered")).toBe(covered);
  });

  it("never covers the list without an open pull request", async () => {
    mockWidth(400);
    const { wrapper } = await setup("/");
    expect(wrapper.get(".page").classes()).not.toContain("page--covered");
  });
});
