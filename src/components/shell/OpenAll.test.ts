import { nextTick } from "vue";
import { mount, type VueWrapper } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Row } from "@/api/types";
import PRismConfirmDialog from "@/components/ui/PRismConfirmDialog.vue";
import PRismIconButton from "@/components/ui/PRismIconButton.vue";
import { makeTestRow } from "@/lib/testFixtures";
import { useToastStore } from "@/stores/toast";

import { backendMock } from "@/testing/backendMock";

vi.mock("@/api", async () => {
  const { backendMock } = await import("@/testing/backendMock");
  return { backend: backendMock };
});

import OpenAll from "./OpenAll.vue";

function makeRow(id: string, number: number, accountId = 1): Row {
  return makeTestRow({
    key: { account_id: accountId, id },
    owner: "acme",
    repo: "web",
    number,
    url: `https://github.com/acme/web/pull/${number}`,
  });
}

function rowsOf(count: number): Row[] {
  return Array.from({ length: count }, (_, index) =>
    makeRow(`PR_${index + 1}`, index + 1),
  );
}

const mounted: VueWrapper[] = [];

function mountOpenAll(rows: readonly Row[]) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const wrapper = mount(OpenAll, {
    props: { rows },
    attachTo: document.body,
    global: { plugins: [pinia] },
  });
  mounted.push(wrapper);
  return { wrapper, toast: useToastStore() };
}

function settle(ms = 0): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function dialog(): HTMLElement | null {
  return document.body.querySelector<HTMLElement>('[role="dialog"]');
}

function dialogButton(text: string): HTMLButtonElement {
  const root = dialog();
  if (root === null) throw new Error("no dialog");
  const found = Array.from(root.querySelectorAll("button")).find(
    (button) => button.textContent?.trim() === text,
  );
  if (found === undefined) throw new Error(`no button ${text}`);
  return found;
}

async function openQuestion(wrapper: VueWrapper): Promise<void> {
  await wrapper.get('[data-open-all="github"]').trigger("click");
  await nextTick();
  await settle();
}

describe("OpenAll", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    document.body.innerHTML = "";
    window.localStorage.clear();
    backendMock.openUrl.mockReset();
    backendMock.openUrl.mockResolvedValue(undefined);
  });

  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("renders Unravel then GitHub with the count in the label and tooltip", () => {
    const four = mountOpenAll(rowsOf(4));
    expect(
      four.wrapper.findAll("[data-open-all]").map((button) => button.attributes("data-open-all")),
    ).toEqual(["unravel", "github"]);
    expect(four.wrapper.get('[data-open-all="unravel"]').attributes("aria-label")).toBe(
      "Open all 4 on Unravel",
    );
    expect(four.wrapper.get('[data-open-all="github"]').attributes("aria-label")).toBe(
      "Open all 4 on GitHub",
    );
    expect(
      four.wrapper.findAllComponents(PRismIconButton).map((button) => button.props("label")),
    ).toEqual(["Open all 4 on Unravel", "Open all 4 on GitHub"]);
    expect(
      four.wrapper.findAllComponents(PRismIconButton).every((button) => button.props("size") === "sm"),
    ).toBe(true);

    const one = mountOpenAll(rowsOf(1));
    expect(one.wrapper.get('[data-open-all="unravel"]').attributes("aria-label")).toBe(
      "Open on Unravel",
    );
    expect(one.wrapper.get('[data-open-all="github"]').attributes("aria-label")).toBe(
      "Open on GitHub",
    );
    expect(
      one.wrapper.findAllComponents(PRismIconButton).map((button) => button.props("label")),
    ).toEqual(["Open on Unravel", "Open on GitHub"]);
  });

  it("renders nothing with no rows", () => {
    const { wrapper } = mountOpenAll([]);
    expect(wrapper.find("[data-open-all]").exists()).toBe(false);
    expect(wrapper.find("button").exists()).toBe(false);
    expect(wrapper.text()).toBe("");
  });

  it("opens every GitHub address in order, awaiting each before the next", async () => {
    const releases: Array<() => void> = [];
    backendMock.openUrl.mockImplementation(
      () =>
        new Promise<void>((resolve) => {
          releases.push(resolve);
        }),
    );
    const { wrapper } = mountOpenAll(rowsOf(2));
    await wrapper.get('[data-open-all="github"]').trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledTimes(1);
    expect(backendMock.openUrl).toHaveBeenLastCalledWith(
      "https://github.com/acme/web/pull/1",
    );

    releases.shift()?.();
    await settle();
    expect(backendMock.openUrl).toHaveBeenCalledTimes(2);
    expect(backendMock.openUrl).toHaveBeenLastCalledWith(
      "https://github.com/acme/web/pull/2",
    );
    releases.shift()?.();
    await settle();
    expect(backendMock.markSeen).not.toHaveBeenCalled();
  });

  it("opens every Unravel address in order", async () => {
    const { wrapper } = mountOpenAll(rowsOf(3));
    await wrapper.get('[data-open-all="unravel"]').trigger("click");
    await settle();
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual([
      "https://www.unravel.sh/acme/web/pull/1",
      "https://www.unravel.sh/acme/web/pull/2",
      "https://www.unravel.sh/acme/web/pull/3",
    ]);
  });

  it("opens a repeated address once and counts addresses in the label", async () => {
    const rows = [
      makeRow("one-a", 1, 1),
      makeRow("one-b", 1, 2),
      makeRow("two", 2, 1),
    ];
    const { wrapper } = mountOpenAll(rows);
    expect(wrapper.get('[data-open-all="github"]').attributes("aria-label")).toBe(
      "Open all 2 on GitHub",
    );
    await wrapper.get('[data-open-all="github"]').trigger("click");
    await settle();
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual([
      "https://github.com/acme/web/pull/1",
      "https://github.com/acme/web/pull/2",
    ]);
  });

  it("stops at a failure and shows one toast for several addresses", async () => {
    backendMock.openUrl
      .mockResolvedValueOnce(undefined)
      .mockRejectedValueOnce(new Error("no browser"))
      .mockResolvedValueOnce(undefined);
    const { wrapper, toast } = mountOpenAll(rowsOf(3));
    await wrapper.get('[data-open-all="github"]').trigger("click");
    await settle();
    expect(backendMock.openUrl).toHaveBeenCalledTimes(2);
    expect(toast.toasts).toHaveLength(1);
    expect(toast.toasts[0]).toMatchObject({
      message: "Couldn't open the links.",
      variant: "danger",
    });
  });

  it("uses the single-link message when the only address fails", async () => {
    backendMock.openUrl.mockRejectedValueOnce(new Error("no browser"));
    const { wrapper, toast } = mountOpenAll(rowsOf(1));
    await wrapper.get('[data-open-all="github"]').trigger("click");
    await settle();
    expect(toast.toasts).toHaveLength(1);
    expect(toast.toasts[0]).toMatchObject({
      message: "Couldn't open the link.",
      variant: "danger",
    });
  });

  it("ignores another click while it is opening", async () => {
    const releases: Array<() => void> = [];
    backendMock.openUrl.mockImplementation(
      () =>
        new Promise<void>((resolve) => {
          releases.push(resolve);
        }),
    );
    const { wrapper } = mountOpenAll(rowsOf(2));
    await wrapper.get('[data-open-all="github"]').trigger("click");
    await wrapper.get('[data-open-all="unravel"]').trigger("click");
    await wrapper.get('[data-open-all="github"]').trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledTimes(1);
    releases.shift()?.();
    await settle();
    expect(backendMock.openUrl).toHaveBeenCalledTimes(2);
    releases.shift()?.();
    await settle();
  });

  it("opens 15 addresses without asking", async () => {
    const { wrapper } = mountOpenAll(rowsOf(15));
    await wrapper.get('[data-open-all="github"]').trigger("click");
    await settle();
    expect(dialog()).toBeNull();
    expect(backendMock.openUrl).toHaveBeenCalledTimes(15);
  });

  it("asks before opening 16 addresses and opens them on confirm", async () => {
    const { wrapper } = mountOpenAll(rowsOf(16));
    await openQuestion(wrapper);
    expect(backendMock.openUrl).not.toHaveBeenCalled();
    const root = dialog();
    if (root === null) throw new Error("no dialog");
    expect(root.textContent).toContain("Open 16 pull requests?");
    expect(root.textContent).toContain("Each one opens in a browser tab of its own.");
    expect(dialogButton("Open all")).toBeTruthy();
    expect(wrapper.findComponent(PRismConfirmDialog).props("open")).toBe(true);

    dialogButton("Open all").click();
    await nextTick();
    await settle();
    expect(wrapper.findComponent(PRismConfirmDialog).props("open")).toBe(false);
    expect(backendMock.openUrl).toHaveBeenCalledTimes(16);
    expect(backendMock.openUrl.mock.calls[0]?.[0]).toBe(
      "https://github.com/acme/web/pull/1",
    );
    expect(backendMock.openUrl.mock.calls[15]?.[0]).toBe(
      "https://github.com/acme/web/pull/16",
    );
  });

  it("opens nothing on Cancel", async () => {
    const { wrapper } = mountOpenAll(rowsOf(16));
    await openQuestion(wrapper);
    dialogButton("Cancel").click();
    await nextTick();
    await settle();
    expect(backendMock.openUrl).not.toHaveBeenCalled();
    expect(wrapper.findComponent(PRismConfirmDialog).props("open")).toBe(false);
  });

  it("opens the addresses from the click even if the rows change while asking", async () => {
    const { wrapper } = mountOpenAll(rowsOf(16));
    await openQuestion(wrapper);
    expect(dialog()?.textContent).toContain("Open 16 pull requests?");
    await wrapper.setProps({ rows: [] });
    await nextTick();
    expect(dialog()?.textContent).toContain("Open 16 pull requests?");
    dialogButton("Open all").click();
    await nextTick();
    await settle();
    expect(backendMock.openUrl).toHaveBeenCalledTimes(16);
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual(
      rowsOf(16).map((row) => row.url),
    );
  });
});
