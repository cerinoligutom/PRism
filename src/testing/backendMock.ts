import { vi, type Mock } from "vitest";

import type { Backend, BackendEvents } from "@/api/backend";

type InboxChangedHandler = (payload: BackendEvents["inbox-changed"]) => void;

let inboxHandler: InboxChangedHandler | null = null;

function on<Name extends keyof BackendEvents>(
  name: Name,
  handler: (payload: BackendEvents[Name]) => void,
): () => void {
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
  resetHandler(): void;
};

const base = {
  getInbox: vi.fn<Backend["getInbox"]>(),
  getPullRequest: vi.fn<Backend["getPullRequest"]>(),
  refreshPullRequest: vi.fn<Backend["refreshPullRequest"]>(),
  findPullRequest: vi.fn<Backend["findPullRequest"]>(),
  takeOpenRequest: vi.fn<Backend["takeOpenRequest"]>(),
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
  resetHandler(): void {
    inboxHandler = null;
  },
};
