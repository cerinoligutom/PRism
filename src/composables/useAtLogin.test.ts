import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h } from "vue";

const backendMock = vi.hoisted(() => ({
  getAtLogin: vi.fn<() => Promise<"off" | "on" | "blocked">>(),
  setAtLogin: vi.fn<(on: boolean) => Promise<"off" | "on" | "blocked">>(),
  openLoginSettings: vi.fn<() => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useToastStore } from "@/stores/toast";
import { useAtLogin, type AtLoginControl } from "./useAtLogin";

function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  const promise = new Promise<T>((res) => {
    resolve = res;
  });
  return { promise, resolve };
}

const mounted: Array<{ unmount: () => void }> = [];

function setup() {
  const pinia = createPinia();
  setActivePinia(pinia);
  const holder: { current: AtLoginControl | null } = { current: null };
  const Host = defineComponent({
    setup() {
      holder.current = useAtLogin();
      return () => h("div");
    },
  });
  const wrapper = mount(Host, { global: { plugins: [pinia] } });
  mounted.push(wrapper);
  const control = holder.current;
  if (control === null) throw new Error("useAtLogin did not run");
  return { wrapper, control, toast: useToastStore() };
}

describe("useAtLogin", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.getAtLogin.mockResolvedValue("off");
    backendMock.setAtLogin.mockImplementation(async (on) => (on ? "on" : "off"));
    backendMock.openLoginSettings.mockResolvedValue(undefined);
  });

  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
  });

  it("asks when mounted and again whenever the window gets the focus", async () => {
    const { control } = setup();
    expect(control.state.value).toBeNull();
    await flushPromises();
    expect(backendMock.getAtLogin).toHaveBeenCalledTimes(1);
    expect(control.state.value).toBe("off");

    backendMock.getAtLogin.mockResolvedValueOnce("on");
    window.dispatchEvent(new Event("focus"));
    await flushPromises();
    expect(backendMock.getAtLogin).toHaveBeenCalledTimes(2);
    expect(control.state.value).toBe("on");
  });

  it("stops asking for the state once unmounted", async () => {
    const { wrapper } = setup();
    await flushPromises();
    wrapper.unmount();
    mounted.pop();
    window.dispatchEvent(new Event("focus"));
    await flushPromises();
    expect(backendMock.getAtLogin).toHaveBeenCalledTimes(1);
  });

  it("keeps the last answer when asking fails", async () => {
    backendMock.getAtLogin.mockResolvedValueOnce("on");
    const { control, toast } = setup();
    await flushPromises();

    backendMock.getAtLogin.mockRejectedValueOnce(new Error("no answer"));
    window.dispatchEvent(new Event("focus"));
    await flushPromises();
    expect(control.state.value).toBe("on");
    expect(toast.toasts).toHaveLength(0);
  });

  it("stays unknown when the first question fails", async () => {
    backendMock.getAtLogin.mockRejectedValueOnce(new Error("no answer"));
    const { control } = setup();
    await flushPromises();
    expect(control.state.value).toBeNull();
  });

  it("sets the state from the system's answer", async () => {
    const { control } = setup();
    await flushPromises();
    backendMock.setAtLogin.mockResolvedValueOnce("blocked");
    await control.set(true);
    expect(backendMock.setAtLogin).toHaveBeenCalledWith(true);
    expect(control.state.value).toBe("blocked");
  });

  it("shows a toast and keeps the last answer when setting fails", async () => {
    backendMock.getAtLogin.mockResolvedValueOnce("off");
    const { control, toast } = setup();
    await flushPromises();
    backendMock.setAtLogin.mockRejectedValueOnce(new Error("no answer"));
    await control.set(true);
    expect(control.state.value).toBe("off");
    expect(toast.toasts).toHaveLength(1);
    expect(toast.toasts[0]).toMatchObject({
      message: "Couldn't change whether PRism opens when you log in.",
      variant: "danger",
    });
  });

  it("opens the system's login settings and shows a toast when that fails", async () => {
    const { control, toast } = setup();
    await flushPromises();
    await control.openSettings();
    expect(backendMock.openLoginSettings).toHaveBeenCalledOnce();
    expect(toast.toasts).toHaveLength(0);

    backendMock.openLoginSettings.mockRejectedValueOnce(new Error("no settings"));
    await control.openSettings();
    expect(toast.toasts).toHaveLength(1);
    expect(toast.toasts[0]).toMatchObject({
      message: "Couldn't open System Settings.",
      variant: "danger",
    });
  });

  it("ignores a slow answer from an earlier question", async () => {
    const slow = deferred<"off" | "on" | "blocked">();
    backendMock.getAtLogin.mockReturnValueOnce(slow.promise);
    const { control } = setup();
    await Promise.resolve();

    backendMock.getAtLogin.mockResolvedValueOnce("on");
    window.dispatchEvent(new Event("focus"));
    await flushPromises();
    expect(control.state.value).toBe("on");

    slow.resolve("off");
    await flushPromises();
    expect(control.state.value).toBe("on");
  });

  it("ignores a slow question after a later switch was moved", async () => {
    const slow = deferred<"off" | "on" | "blocked">();
    backendMock.getAtLogin.mockReturnValueOnce(slow.promise);
    const { control } = setup();
    await control.set(true);
    expect(control.state.value).toBe("on");

    slow.resolve("off");
    await flushPromises();
    expect(control.state.value).toBe("on");
  });
});
