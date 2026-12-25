import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Account } from "@/api/types";

const backendMock = vi.hoisted(() => ({
  listAccounts: vi.fn<() => Promise<Account[]>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const ADA: Account = {
  id: 1,
  login: "ada",
  label: "Personal",
  avatar_url: null,
  scopes: [],
};

async function loadRouter() {
  vi.resetModules();
  window.history.replaceState({}, "", "/");
  const { createPinia, setActivePinia } = await import("pinia");
  setActivePinia(createPinia());
  const { router } = await import("./router");
  return router;
}

describe("router welcome guard", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("sends every address to welcome when there is no account", async () => {
    backendMock.listAccounts.mockResolvedValue([]);
    const router = await loadRouter();
    await router.push("/settings/inbox");
    expect(router.currentRoute.value.path).toBe("/welcome");
    await router.push("/activity");
    expect(router.currentRoute.value.path).toBe("/welcome");
  });

  it("sends welcome to the inbox when there is an account", async () => {
    backendMock.listAccounts.mockResolvedValue([ADA]);
    const router = await loadRouter();
    await router.push("/welcome");
    expect(router.currentRoute.value.path).toBe("/");
  });

  it("has a guide route named guide", async () => {
    backendMock.listAccounts.mockResolvedValue([ADA]);
    const router = await loadRouter();
    await router.push("/guide");
    expect(router.currentRoute.value.name).toBe("guide");
    expect(router.currentRoute.value.path).toBe("/guide");
  });

  it("sends unknown settings panels to inbox", async () => {
    backendMock.listAccounts.mockResolvedValue([ADA]);
    const router = await loadRouter();
    await router.push("/settings/unknown");
    expect(router.currentRoute.value.path).toBe("/settings/inbox");
  });

  it("sends settings to the inbox panel", async () => {
    backendMock.listAccounts.mockResolvedValue([ADA]);
    const router = await loadRouter();
    await router.push("/settings");
    expect(router.currentRoute.value.path).toBe("/settings/inbox");
  });

  it("doesn't load the page again when the browser refuses another address", async () => {
    backendMock.listAccounts.mockResolvedValue([ADA]);
    const changes = [
      vi.spyOn(window.history, "pushState"),
      vi.spyOn(window.history, "replaceState"),
    ];
    const router = await loadRouter();
    const loads = [
      vi.spyOn(window.location, "assign").mockImplementation(() => undefined),
      vi.spyOn(window.location, "replace").mockImplementation(() => undefined),
    ];
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    for (const change of changes) {
      change.mockImplementation(() => {
        throw new DOMException("More than 100 times per 10 seconds", "SecurityError");
      });
    }

    await router.push("/activity");
    await router.replace("/archive");

    expect(router.currentRoute.value.path).toBe("/archive");
    for (const load of loads) expect(load).not.toHaveBeenCalled();
  });

  it("moves nowhere when accounts cannot be loaded", async () => {
    backendMock.listAccounts.mockRejectedValue(new Error("offline"));
    const router = await loadRouter();
    await router.push("/settings/inbox");
    expect(router.currentRoute.value.path).toBe("/settings/inbox");
  });
});
