import { vi, type Mock } from "vitest";

import type { Backend, BackendEvents } from "@/api/backend";

type InboxChangedHandler = (payload: BackendEvents["inbox-changed"]) => void;
type HistoryChangedHandler = (payload: BackendEvents["history-changed"]) => void;

let inboxHandler: InboxChangedHandler | null = null;
let historyHandler: HistoryChangedHandler | null = null;

function on<Name extends keyof BackendEvents>(
  name: Name,
  handler: (payload: BackendEvents[Name]) => void,
): () => void {
  if (name === "history-changed") {
    const listener: HistoryChangedHandler = (payload) => {
      Reflect.apply(handler, undefined, [payload]);
    };
    historyHandler = listener;
    return () => {
      if (historyHandler === listener) historyHandler = null;
    };
  }
  if (name !== "inbox-changed") return () => undefined;
  const listener: InboxChangedHandler = (payload) => {
    Reflect.apply(handler, undefined, [payload]);
  };
  inboxHandler = listener;
  return () => {
    if (inboxHandler === listener) inboxHandler = null;
  };
}

type MockedBackend = {
  [Name in Exclude<keyof Backend, "on">]: Mock<Backend[Name]>;
} & {
  on: Mock<Backend["on"]>;
  emitInbox(): void;
  emitHistory(statuses: BackendEvents["history-changed"]): void;
  resetHandler(): void;
};

const base = {
  getInbox: vi.fn<Backend["getInbox"]>(),
  getPullRequest: vi.fn<Backend["getPullRequest"]>(),
  refreshPullRequest: vi.fn<Backend["refreshPullRequest"]>(),
  findPullRequest: vi.fn<Backend["findPullRequest"]>(),
  pageReady: vi.fn<Backend["pageReady"]>(),
  markSeen: vi.fn<Backend["markSeen"]>(),
  markAllSeen: vi.fn<Backend["markAllSeen"]>(),
  markDone: vi.fn<Backend["markDone"]>(),
  undoDone: vi.fn<Backend["undoDone"]>(),
  archive: vi.fn<Backend["archive"]>(),
  unarchive: vi.fn<Backend["unarchive"]>(),
  getArchive: vi.fn<Backend["getArchive"]>(),
  getActivity: vi.fn<Backend["getActivity"]>(),
  getSettings: vi.fn<Backend["getSettings"]>(),
  saveSettings: vi.fn<Backend["saveSettings"]>(),
  listAccounts: vi.fn<Backend["listAccounts"]>(),
  signIn: vi.fn<Backend["signIn"]>(),
  cancelSignIn: vi.fn<Backend["cancelSignIn"]>(),
  renameAccount: vi.fn<Backend["renameAccount"]>(),
  removeAccount: vi.fn<Backend["removeAccount"]>(),
  githubAccessUrl: vi.fn<Backend["githubAccessUrl"]>(),
  listRepositories: vi.fn<Backend["listRepositories"]>(),
  refreshRepositories: vi.fn<Backend["refreshRepositories"]>(),
  trackRepository: vi.fn<Backend["trackRepository"]>(),
  getSyncStatus: vi.fn<Backend["getSyncStatus"]>(),
  syncNow: vi.fn<Backend["syncNow"]>(),
  getWorkStats: vi.fn<Backend["getWorkStats"]>(),
  loadHistory: vi.fn<Backend["loadHistory"]>(),
  getHistoryStatus: vi.fn<Backend["getHistoryStatus"]>(),
  getAtLogin: vi.fn<Backend["getAtLogin"]>(async () => "off"),
  setAtLogin: vi.fn<Backend["setAtLogin"]>(async (on) => (on ? "on" : "off")),
  openLoginSettings: vi.fn<Backend["openLoginSettings"]>(async () => undefined),
  getAppInfo: vi.fn<Backend["getAppInfo"]>(),
  checkForUpdate: vi.fn<Backend["checkForUpdate"]>(),
  installUpdate: vi.fn<Backend["installUpdate"]>(),
  openUrl: vi.fn<Backend["openUrl"]>(),
  setTheme: vi.fn<Backend["setTheme"]>(async () => undefined),
  on: vi.fn<Backend["on"]>(on),
};

export const backendMock: MockedBackend = {
  ...base,
  emitInbox(): void {
    inboxHandler?.({ revision: 2 });
  },
  emitHistory(statuses): void {
    historyHandler?.(statuses);
  },
  resetHandler(): void {
    inboxHandler = null;
    historyHandler = null;
  },
};
