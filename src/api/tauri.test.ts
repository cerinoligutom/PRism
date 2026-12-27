import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Settings } from "./types";

const coreMock = vi.hoisted(() => {
  class Channel<T = unknown> {
    onmessage: (value: T) => void = () => undefined;
  }
  return {
    invoke: vi.fn<(command: string, args?: Record<string, unknown>) => Promise<unknown>>(),
    Channel,
  };
});

const eventMock = vi.hoisted(() => ({
  listen: vi.fn<
    (name: string, handler: (event: { payload: unknown }) => void) => Promise<() => void>
  >(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: coreMock.invoke,
  Channel: coreMock.Channel,
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: eventMock.listen }));

import { createTauriBackend } from "./tauri";

function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  const promise = new Promise<T>((res) => {
    resolve = res;
  });
  return { promise, resolve };
}

describe("Tauri backend", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    coreMock.invoke.mockResolvedValue(undefined);
  });

  it("calls commands by their snake case names with camelCase arguments", async () => {
    const backend = createTauriBackend();
    const key = { account_id: 1, id: "PR_1" };
    await backend.getInbox();
    expect(coreMock.invoke).toHaveBeenLastCalledWith("get_inbox");
    await backend.getPullRequest(key);
    expect(coreMock.invoke).toHaveBeenLastCalledWith("get_pull_request", { key });
    await backend.findPullRequest("acme", "web", 482);
    expect(coreMock.invoke).toHaveBeenLastCalledWith("find_pull_request", {
      owner: "acme",
      repo: "web",
      number: 482,
    });
    await backend.pageReady();
    expect(coreMock.invoke).toHaveBeenLastCalledWith("page_ready");
    await backend.markSeen(key, ["ask-1"]);
    expect(coreMock.invoke).toHaveBeenLastCalledWith("mark_seen", {
      key,
      asks: ["ask-1"],
    });
    await backend.markAllSeen(null);
    expect(coreMock.invoke).toHaveBeenLastCalledWith("mark_all_seen", { accountId: null });
    await backend.archive([key]);
    expect(coreMock.invoke).toHaveBeenLastCalledWith("archive", { keys: [key] });
    await backend.renameAccount(1, "Work");
    expect(coreMock.invoke).toHaveBeenLastCalledWith("rename_account", {
      accountId: 1,
      label: "Work",
    });
    await backend.trackRepository(1, "acme", "web", true);
    expect(coreMock.invoke).toHaveBeenLastCalledWith("track_repository", {
      accountId: 1,
      owner: "acme",
      name: "web",
      tracked: true,
    });
    await backend.openUrl("https://github.com/acme/web/pull/1");
    expect(coreMock.invoke).toHaveBeenLastCalledWith("open_url", {
      url: "https://github.com/acme/web/pull/1",
    });
    await backend.setTheme("dark");
    expect(coreMock.invoke).toHaveBeenLastCalledWith("set_theme", { theme: "dark" });
  });

  it("saves the whole settings document", async () => {
    const backend = createTauriBackend();
    const settings: Settings = {
      sections: [],
      recent_days: 30,
      signals: {
        conversations: true,
        reviews: true,
        team_reviews: false,
        changes_requested: true,
        problems: true,
        ready: true,
      },
      notifications: true,
      views: [],
      archive_after_days: 30,
      sync_seconds: 60,
      check_for_updates: false,
      tray_icon: true,
      tray_menu: { layout: "folded", full_rows: false, row_end: "place", limit: 15 },
      told_it_keeps_running: false,
      last_seen_version: null,
    };
    coreMock.invoke.mockResolvedValueOnce(settings);
    expect(await backend.saveSettings(settings)).toBe(settings);
    expect(coreMock.invoke).toHaveBeenCalledWith("save_settings", { settings });
  });

  it("passes a Channel as onPrompt for signIn", async () => {
    const backend = createTauriBackend();
    const account = { id: 1, login: "ada", label: "Work", avatar_url: null, scopes: [] };
    coreMock.invoke.mockResolvedValueOnce(account);
    const prompted: unknown[] = [];
    const result = await backend.signIn({ kind: "new", label: "Work" }, (prompt) => {
      prompted.push(prompt);
    });
    expect(result).toBe(account);
    const call = coreMock.invoke.mock.calls.at(-1);
    expect(call?.[0]).toBe("sign_in");
    const args = call?.[1];
    expect(args?.target).toEqual({ kind: "new", label: "Work" });
    const channel = args?.onPrompt;
    expect(channel).toBeInstanceOf(coreMock.Channel);
    if (channel instanceof coreMock.Channel) {
      channel.onmessage({ user_code: "ABCD", verification_uri: "https://github.com" });
    }
    expect(prompted).toEqual([{ user_code: "ABCD", verification_uri: "https://github.com" }]);
  });

  it("unsubscribes a listener at once, even before listen resolves", async () => {
    const backend = createTauriBackend();
    const pending = deferred<() => void>();
    eventMock.listen.mockReturnValueOnce(pending.promise);
    const handler = vi.fn();
    const off = backend.on("inbox-changed", handler);
    expect(typeof off).toBe("function");
    expect(eventMock.listen).toHaveBeenCalledWith("inbox-changed", expect.any(Function));
    off();
    const unlisten = vi.fn();
    pending.resolve(unlisten);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(unlisten).toHaveBeenCalledOnce();
    expect(handler).not.toHaveBeenCalled();
  });

  it("never delivers an event after unsubscribing", async () => {
    const backend = createTauriBackend();
    const capture: { listener: ((event: { payload: unknown }) => void) | null } = {
      listener: null,
    };
    eventMock.listen.mockImplementationOnce((_name, callback) => {
      capture.listener = callback;
      return Promise.resolve(() => undefined);
    });
    const handler = vi.fn();
    const off = backend.on("inbox-changed", handler);
    await new Promise((resolve) => setTimeout(resolve, 0));
    capture.listener?.({ payload: { revision: 2 } });
    expect(handler).toHaveBeenCalledWith({ revision: 2 });
    off();
    capture.listener?.({ payload: { revision: 3 } });
    expect(handler).toHaveBeenCalledOnce();
  });
});
