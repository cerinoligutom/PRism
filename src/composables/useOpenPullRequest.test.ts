import { defineComponent, h } from "vue";
import { mount } from "@vue/test-utils";
import { createMemoryHistory, createRouter } from "vue-router";
import { describe, expect, it } from "vitest";

import type { PullRequestKey } from "@/api/types";
import { keyText } from "@/lib/keys";
import { parsePrQuery, useOpenPullRequest } from "./useOpenPullRequest";

const KEY: PullRequestKey = { account_id: 1, id: "PR_1" };
const OTHER: PullRequestKey = { account_id: 2, id: "PR_kwDO_abc" };

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

async function harness() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: defineComponent({ render: () => h("div") }) },
      { path: "/list/:name", component: defineComponent({ render: () => h("div") }) },
    ],
  });
  await router.push("/");
  await router.isReady();
  const holder: { api: ReturnType<typeof useOpenPullRequest> | null } = { api: null };
  const Temp = defineComponent({
    setup() {
      holder.api = useOpenPullRequest();
      return () => h("div");
    },
  });
  const wrapper = mount(Temp, { global: { plugins: [router] } });
  return { router, holder, wrapper };
}

describe("open pull request query helpers", () => {
  it("formats and parses the pr query", () => {
    expect(keyText(KEY)).toBe("1:PR_1");
    expect(parsePrQuery("1:PR_1")).toEqual(KEY);
    expect(parsePrQuery("2:PR:with:colons")).toEqual({
      account_id: 2,
      id: "PR:with:colons",
    });
  });

  it.each([null, "", "abc", "1:", ":PR_1", "0:PR_1", "-1:PR_1", "x:PR_1"])(
    "rejects the malformed value %s",
    (value) => {
      expect(parsePrQuery(value)).toBeNull();
    },
  );
});

describe("useOpenPullRequest", () => {
  it("opens on the route query and keeps other query values", async () => {
    const { router, holder } = await harness();
    await router.push("/?foo=bar");
    await settle();
    expect(holder.api?.current.value).toBeNull();

    await holder.api?.open(KEY, "reply:0");
    expect(router.currentRoute.value.query.pr).toBe("1:PR_1");
    expect(router.currentRoute.value.query.ask).toBe("reply:0");
    expect(router.currentRoute.value.query.foo).toBe("bar");
    expect(holder.api?.current.value).toEqual({ key: KEY, ask: "reply:0" });
  });

  it("opens without an ask and clears the ask when opening another", async () => {
    const { router, holder } = await harness();
    await holder.api?.open(KEY, "mention:0");
    await holder.api?.open(OTHER);
    expect(router.currentRoute.value.query.pr).toBe("2:PR_kwDO_abc");
    expect(router.currentRoute.value.query.ask).toBeUndefined();
    expect(holder.api?.current.value).toEqual({ key: OTHER, ask: null });
  });

  it("closes by removing pr and ask but keeping the rest of the query", async () => {
    const { router, holder } = await harness();
    await router.push("/list/authored?sort=newest");
    await settle();
    await holder.api?.open(KEY, "mention:0");
    await holder.api?.close();
    expect(router.currentRoute.value.path).toBe("/list/authored");
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    expect(router.currentRoute.value.query.ask).toBeUndefined();
    expect(router.currentRoute.value.query.sort).toBe("newest");
    expect(holder.api?.current.value).toBeNull();
  });

  it("lets Back close the pane", async () => {
    const { router, holder } = await harness();
    await holder.api?.open(KEY);
    expect(router.currentRoute.value.query.pr).toBe("1:PR_1");
    router.back();
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    expect(holder.api?.current.value).toBeNull();
  });

  it("replaces the history entry when asked, so Back still closes the pane", async () => {
    const { router, holder } = await harness();
    await holder.api?.open(KEY, "reply:0");
    await holder.api?.open(OTHER, null, { replace: true });
    expect(router.currentRoute.value.query.pr).toBe("2:PR_kwDO_abc");
    expect(router.currentRoute.value.query.ask).toBeUndefined();
    router.back();
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("reloads with the pane open from the route query", async () => {
    const { router, holder } = await harness();
    await router.push("/?pr=1:PR_1&ask=reply:0");
    await settle();
    expect(holder.api?.current.value).toEqual({ key: KEY, ask: "reply:0" });
  });
});
