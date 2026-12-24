import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

const backendMock = vi.hoisted(() => ({
  openUrl: vi.fn<(url: string) => Promise<void>>(),
  githubAccessUrl: vi.fn<() => Promise<string>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useToastStore } from "@/stores/toast";
import { useOpenLink } from "./useOpenLink";

describe("useOpenLink", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setActivePinia(createPinia());
    backendMock.openUrl.mockResolvedValue(undefined);
    backendMock.githubAccessUrl.mockResolvedValue(
      "https://github.com/settings/applications",
    );
  });

  it("opens an address and returns true without a toast", async () => {
    const { openLink } = useOpenLink();
    await expect(openLink("https://github.com/acme/web/pull/1")).resolves.toBe(true);
    expect(backendMock.openUrl).toHaveBeenCalledWith(
      "https://github.com/acme/web/pull/1",
    );
    expect(useToastStore().toasts).toHaveLength(0);
  });

  it("shows a danger toast and returns false when the address fails to open", async () => {
    backendMock.openUrl.mockRejectedValueOnce(new Error("no browser"));
    const { openLink } = useOpenLink();
    await expect(openLink("https://github.com/acme/web/pull/1")).resolves.toBe(false);
    const toasts = useToastStore().toasts;
    expect(toasts).toHaveLength(1);
    expect(toasts[0]).toMatchObject({
      message: "Couldn't open the link.",
      variant: "danger",
    });
  });

  it("asks for the access page address first and opens it", async () => {
    const { openGitHubAccess } = useOpenLink();
    await expect(openGitHubAccess()).resolves.toBe(true);
    expect(backendMock.githubAccessUrl).toHaveBeenCalledOnce();
    expect(backendMock.openUrl).toHaveBeenCalledWith(
      "https://github.com/settings/applications",
    );
    expect(useToastStore().toasts).toHaveLength(0);
  });

  it("shows one toast and returns false when the address can't be found", async () => {
    backendMock.githubAccessUrl.mockRejectedValueOnce(new Error("no backend"));
    const { openGitHubAccess } = useOpenLink();
    await expect(openGitHubAccess()).resolves.toBe(false);
    expect(backendMock.openUrl).not.toHaveBeenCalled();
    expect(useToastStore().toasts).toHaveLength(1);
    expect(useToastStore().toasts[0]?.message).toBe("Couldn't open the link.");
  });

  it("shows one toast and returns false when opening the access page fails", async () => {
    backendMock.openUrl.mockRejectedValueOnce(new Error("no browser"));
    const { openGitHubAccess } = useOpenLink();
    await expect(openGitHubAccess()).resolves.toBe(false);
    expect(backendMock.githubAccessUrl).toHaveBeenCalledOnce();
    expect(useToastStore().toasts).toHaveLength(1);
    expect(useToastStore().toasts[0]?.variant).toBe("danger");
  });
});
