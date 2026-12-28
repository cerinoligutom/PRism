import { afterEach, describe, expect, it, vi } from "vitest";

async function loadDemo() {
  vi.resetModules();
  const { createPinia, setActivePinia } = await import("pinia");
  setActivePinia(createPinia());
  const { createDemoBackend, DEMO_OPEN_MESSAGE } = await import("./index");
  const { useToastStore } = await import("@/stores/toast");
  return {
    backend: createDemoBackend("default"),
    toast: useToastStore(),
    message: DEMO_OPEN_MESSAGE,
  };
}

describe("demo backend links", () => {
  afterEach(() => {
    vi.unstubAllEnvs();
    vi.restoreAllMocks();
  });

  it("shows the app's toast instead of opening a window on the website", async () => {
    vi.stubEnv("MODE", "demo");
    const open = vi.spyOn(window, "open").mockImplementation(() => null);
    const { backend, toast, message } = await loadDemo();

    await backend.openUrl("https://github.com/acme/web/pull/482");

    expect(open).not.toHaveBeenCalled();
    expect(toast.toasts).toHaveLength(1);
    expect(message).toBe("In the app, this opens on GitHub.");
    expect(toast.toasts[0]?.message).toBe(message);
  });

  it("still opens a window in development", async () => {
    vi.stubEnv("MODE", "development");
    const open = vi.spyOn(window, "open").mockImplementation(() => null);
    const { backend, toast } = await loadDemo();
    const url = "https://github.com/acme/web/pull/482";

    await backend.openUrl(url);

    expect(open).toHaveBeenCalledWith(url, "_blank", "noopener");
    expect(toast.toasts).toHaveLength(0);
  });
});
