import { beforeEach, describe, expect, it, vi } from "vitest";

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

  it("moves nowhere when accounts cannot be loaded", async () => {
    backendMock.listAccounts.mockRejectedValue(new Error("offline"));
    const router = await loadRouter();
    await router.push("/settings/inbox");
    expect(router.currentRoute.value.path).toBe("/settings/inbox");
  });
});
