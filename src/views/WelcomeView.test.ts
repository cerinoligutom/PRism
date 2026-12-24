import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h } from "vue";
import { createMemoryHistory, createRouter } from "vue-router";

import type { Account, SignInTarget } from "@/api/types";
import WelcomeView from "./WelcomeView.vue";

const backendMock = vi.hoisted(() => ({
  listAccounts: vi.fn<() => Promise<Account[]>>(),
  signIn: vi.fn<
    (target: SignInTarget, onPrompt: () => void) => Promise<Account>
  >(),
  cancelSignIn: vi.fn<() => Promise<void>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const ADA: Account = {
  id: 1,
  login: "ada",
  label: "Personal",
  avatar_url: null,
  scopes: [],
};

describe("WelcomeView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.listAccounts.mockResolvedValue([ADA]);
    backendMock.signIn.mockResolvedValue(ADA);
    backendMock.cancelSignIn.mockResolvedValue(undefined);
    backendMock.openUrl.mockResolvedValue(undefined);
  });

  it("signs in and opens the inbox", async () => {
    const pinia = createPinia();
    setActivePinia(pinia);
    const Empty = defineComponent({ render: () => h("div") });
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: "/welcome", component: WelcomeView },
        { path: "/", component: Empty },
      ],
    });
    await router.push("/welcome");
    await router.isReady();
    const wrapper = mount(WelcomeView, { global: { plugins: [pinia, router] } });
    await wrapper.get(".welcome__act button").trigger("click");
    await flushPromises();
    expect(router.currentRoute.value.path).toBe("/");
  });
});
