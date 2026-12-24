import { defineComponent, h } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Row } from "@/api/types";
import { makeTestPerson, makeTestRow } from "@/lib/testFixtures";

const backendMock = vi.hoisted(() => ({
  openUrl: vi.fn<(url: string) => Promise<void>>(),
  archive: vi.fn(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useToastStore } from "@/stores/toast";
import PullRequestPane from "./PullRequestPane.vue";

const Empty = defineComponent({ render: () => h("div") });
const ROW: Row = makeTestRow({
  key: { account_id: 1, id: "PR_1" },
  owner: "acme",
  repo: "web",
  number: 482,
  title: "Cache GraphQL answers by cursor pair",
  author: makeTestPerson("you"),
  status: "changes_requested",
  status_since: Math.floor(Date.now() / 1000) - 4 * 3600,
  additions: 847,
  deletions: 203,
  changed_files: 12,
  head_branch: "perf/cache-pairs",
  base_branch: "main",
  labels: [{ name: "performance", color: "a371f7" }],
});

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

async function setup(row: Row | null = ROW) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: "/", component: Empty }],
  });
  await router.push("/?pr=1:PR_1");
  await router.isReady();
  const wrapper = mount(PullRequestPane, {
    props: { pullRequest: ROW.key, ask: null, row },
    global: { plugins: [pinia, router] },
  });
  return { wrapper, router, pinia };
}

describe("PullRequestPane", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.openUrl.mockResolvedValue(undefined);
    window.localStorage.clear();
  });

  it("shows the reference, title and meta line from the row", async () => {
    const { wrapper } = await setup();
    expect(wrapper.get(".detail__ref").text()).toBe("acme/web #482");
    expect(wrapper.get(".detail__title").text()).toBe("Cache GraphQL answers by cursor pair");
    const meta = wrapper.get(".detail__meta").text();
    expect(meta).toContain("Changes requested");
    expect(meta).toContain("perf/cache-pairs");
    expect(meta).toContain("main");
    expect(meta).toContain("+847");
    expect(meta).toContain("-203");
    expect(meta).toContain("12 files");
    expect(meta).toContain("performance");
  });

  it("can be closed before anything about the pull request is known", async () => {
    const { wrapper, router } = await setup(null);
    expect(wrapper.find(".detail__title").exists()).toBe(false);
    await wrapper.get('button[aria-label="Close detail pane"]').trigger("click");
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("opens the pull request on GitHub", async () => {
    const { wrapper } = await setup();
    const button = wrapper.findAll("button").find((item) =>
      item.text().includes("Open on GitHub"),
    );
    await button?.trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledWith(ROW.url);
  });

  it("closes the pane from the close button", async () => {
    const { wrapper, router } = await setup();
    const close = wrapper.get('button[aria-label="Close detail pane"]');
    await close.trigger("click");
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("archives the row and closes the pane", async () => {
    const { wrapper, router, pinia } = await setup();
    useToastStore(pinia);
    const archive = wrapper.get('button[aria-label="Archive pull request"]');
    await archive.trigger("click");
    await settle();
    expect(backendMock.archive).toHaveBeenCalledWith([ROW.key]);
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });
});
