import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import ListPage from "./ListPage.vue";

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

async function mountPage() {
  const pinia = createPinia();
  setActivePinia(pinia);
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: { template: "<div />" } },
      { path: "/guide", component: { template: "<div />" } },
    ],
  });
  await router.push("/");
  await router.isReady();
  const wrapper = mount(ListPage, {
    props: { title: "Inbox", summary: "1 needs you" },
    attachTo: document.body,
    global: {
      plugins: [pinia, router],
      stubs: {
        PageWithPane: { template: "<div><slot /></div>" },
        ListBanners: true,
      },
    },
  });
  await nextTick();
  return { wrapper, router };
}

describe("ListPage", () => {
  beforeEach(() => {
    document.body.innerHTML = "";
  });

  afterEach(() => {
    document.body.innerHTML = "";
  });

  it("puts the search, the legend and the view options in the default actions", async () => {
    const { wrapper } = await mountPage();
    const tools = wrapper.get(".page-head__tools");
    expect(tools.find("input[data-search-input]").exists()).toBe(true);
    expect(tools.findAll("button").map((button) => button.attributes("aria-label"))).toEqual([
      "What the icons mean",
      "View options",
    ]);
    wrapper.unmount();
  });

  it("opens the legend from the default actions", async () => {
    const { wrapper } = await mountPage();
    await wrapper.get('button[aria-label="What the icons mean"]').trigger("click");
    await nextTick();
    await settle();
    expect(document.body.textContent).toContain("Open the guide");
    expect(document.body.querySelector(".prism-popover__content--lg")).not.toBeNull();
    wrapper.unmount();
  });
});
