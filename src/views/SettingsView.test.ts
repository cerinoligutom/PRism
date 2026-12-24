import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createMemoryHistory, createRouter } from "vue-router";

import { useSettingsStore } from "@/stores/settings";
import SettingsView from "./SettingsView.vue";

vi.mock("@/api", () => ({ backend: {} }));

async function setup(path: string) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: "/settings/:panel?", component: SettingsView }],
  });
  await router.push(path);
  await router.isReady();
  const wrapper = mount(SettingsView, { global: { plugins: [pinia, router] } });
  return { wrapper, settings: useSettingsStore(), router };
}

describe("SettingsView", () => {
  beforeEach(() => {
    vi.resetAllMocks();
  });

  it("shows no navigation or panel until settings have loaded", async () => {
    const { wrapper, settings } = await setup("/settings/inbox");
    expect(wrapper.text()).toContain("Settings");
    expect(wrapper.find(".settings__body").exists()).toBe(false);
    expect(wrapper.find(".settings__nav").exists()).toBe(false);
    expect(wrapper.find(".settings__panel").exists()).toBe(false);
    settings.loaded = true;
    await flushPromises();
    expect(wrapper.find(".settings__nav").exists()).toBe(true);
    expect(wrapper.find(".settings__panel").exists()).toBe(true);
  });

  it("starts another panel at the top", async () => {
    const { wrapper, settings, router } = await setup("/settings/unknown");
    settings.loaded = true;
    await flushPromises();
    const scroll = wrapper.get(".settings__scroll").element;
    scroll.scrollTop = 400;
    await router.push("/settings/appearance");
    await flushPromises();
    expect(scroll.scrollTop).toBe(0);
  });

  it("shows the inbox panel for an unknown panel name", async () => {
    const { wrapper, settings } = await setup("/settings/unknown");
    settings.loaded = true;
    await flushPromises();
    expect(wrapper.find('a[href="/settings/accounts"]').exists()).toBe(true);
    expect(wrapper.text()).toContain("What gets a dot");
  });
});
