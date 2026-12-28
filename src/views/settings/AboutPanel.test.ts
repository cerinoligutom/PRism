import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { AppInfo } from "@/api/types";
import { appInfoCopyLine } from "@/lib/appInfo";
import { useSettingsStore } from "@/stores/settings";
import { useToastStore } from "@/stores/toast";
import { useUpdatesStore } from "@/stores/updates";
import AboutPanel from "./AboutPanel.vue";

const backendMock = vi.hoisted(() => ({
  getAppInfo: vi.fn<() => Promise<AppInfo>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
  installUpdate: vi.fn<() => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const INFO: AppInfo = {
  version: "2.0.0",
  commit: "8f2c1d9",
  built_at: "2026-12-24T09:00:00Z",
  os: "macos",
  arch: "arm64",
};

const writeText = vi.fn<(text: string) => Promise<void>>();

function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  const promise = new Promise<T>((res) => {
    resolve = res;
  });
  return { promise, resolve };
}

async function setup() {
  const pinia = createPinia();
  setActivePinia(pinia);
  useSettingsStore().loaded = true;
  const wrapper = mount(AboutPanel, {
    global: { plugins: [pinia] },
    attachTo: document.body,
  });
  await flushPromises();
  return { wrapper, updates: useUpdatesStore(), pinia, toast: useToastStore() };
}

describe("AboutPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.getAppInfo.mockResolvedValue(INFO);
    backendMock.openUrl.mockResolvedValue(undefined);
    backendMock.installUpdate.mockResolvedValue(undefined);
    writeText.mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText },
      configurable: true,
    });
  });

  afterEach(() => {
    document.body.innerHTML = "";
  });

  it("shows the app info, copies it as one line and says what happened", async () => {
    const { wrapper, toast } = await setup();
    expect(wrapper.text()).toContain("PRism 2.0.0");
    expect(wrapper.text()).toContain(
      "Built from 8f2c1d9 on 24 December 2026, for macOS on arm64",
    );
    expect(
      wrapper.findAll(".option__name").some((name) => name.text() === "Check for updates"),
    ).toBe(true);
    expect(wrapper.text()).not.toContain("PRism 2.0.0 is running");
    await wrapper.get('button[aria-label="Copy version information"]').trigger("click");
    await flushPromises();
    expect(writeText).toHaveBeenCalledWith(appInfoCopyLine(INFO));
    expect(toast.toasts.at(-1)?.message).toBe("Version information copied");

    writeText.mockRejectedValueOnce(new Error("denied"));
    await wrapper.get('button[aria-label="Copy version information"]').trigger("click");
    await flushPromises();
    expect(toast.toasts.at(-1)?.message).toBe("Couldn't copy the version information.");
  });

  it("says Asking GitHub without dots and turns the Check now icon while checking", async () => {
    const { wrapper } = await setup();
    expect(
      wrapper.findAll("button").some((button) => button.text() === "Check now"),
    ).toBe(true);
    const updates = useUpdatesStore();
    updates.state = { kind: "checking" };
    await flushPromises();
    expect(wrapper.text()).toContain("Asking GitHub");
    expect(wrapper.text()).not.toContain("Asking GitHub...");
    const check = wrapper.findAll("button").find((button) =>
      button.text().includes("Check now"),
    );
    expect(check?.attributes("aria-disabled")).toBe("true");
    expect(check?.attributes("aria-busy")).toBe("true");
    expect(check?.find(".icon--spin").exists()).toBe(true);
  });

  it("shows an available update, its notes and a busy install button", async () => {
    const pending = deferred<void>();
    backendMock.installUpdate.mockReturnValue(pending.promise);
    const { wrapper, updates } = await setup();
    updates.state = {
      kind: "available",
      update: { version: "2.1.0", notes: "- Faster sync." },
      since: Math.floor(Date.now() / 1000),
    };
    await flushPromises();
    expect(wrapper.text()).toContain("PRism 2.1.0 is available.");
    expect(wrapper.text()).toContain("Installing it restarts PRism.");
    const whatNew = wrapper.findAll("button").find((button) =>
      button.text() === "What's new",
    );
    await whatNew?.trigger("click");
    await flushPromises();
    expect(document.body.textContent).toContain("What's new in 2.1.0");
    expect(document.body.textContent).toContain("Faster sync.");

    const install = wrapper.findAll("button").find((button) =>
      button.text().includes("Install and restart"),
    );
    await install?.trigger("click");
    await flushPromises();
    expect(updates.state.kind).toBe("installing");
    const busy = wrapper.findAll("button").find((button) =>
      button.text().includes("Install and restart"),
    );
    expect(busy?.attributes("aria-disabled")).toBe("true");
    expect(busy?.attributes("aria-busy")).toBe("true");
    await busy?.trigger("click");
    expect(backendMock.installUpdate).toHaveBeenCalledOnce();
  });

  it("reports a failed check and a failed install with a download link", async () => {
    const { wrapper, updates } = await setup();
    updates.state = {
      kind: "check_failed",
      message: "Couldn't check for updates. Try again later.",
    };
    await flushPromises();
    expect(wrapper.get('[role="alert"]').text()).toBe(
      "Couldn't check for updates. Try again later.",
    );

    updates.state = {
      kind: "install_failed",
      update: { version: "2.1.0", notes: null },
      since: 1,
      message:
        "Couldn't install the update. Try again, or download it from GitHub.",
    };
    await flushPromises();
    expect(wrapper.text()).toContain(
      "Couldn't install the update. Try again, or download it from GitHub.",
    );
    const download = wrapper.findAll("button").find((button) =>
      button.text().includes("Download from GitHub"),
    );
    await download?.trigger("click");
    await flushPromises();
    expect(backendMock.openUrl).toHaveBeenCalledWith(
      "https://github.com/cerinoligutom/PRism/releases",
    );
  });

  it("opens the full changelog and the issue page", async () => {
    const { wrapper } = await setup();
    const whatsNewRow = wrapper.findAll(".option").find((row) =>
      row.text().includes("What changed in each version"),
    );
    await whatsNewRow?.get("button").trigger("click");
    await flushPromises();
    expect(document.body.textContent).toContain("What's new");
    expect(document.body.textContent).toContain("The inbox. Each open pull request");

    const reportRow = wrapper.findAll(".option").find((row) =>
      row.text().includes("Report a problem"),
    );
    await reportRow?.get("button").trigger("click");
    await flushPromises();
    expect(backendMock.openUrl).toHaveBeenCalledWith(
      "https://github.com/cerinoligutom/PRism/issues/new",
    );
  });
});
