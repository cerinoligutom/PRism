import type { Backend, BackendEvents } from "./backend";

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function loadBackend(): Promise<Backend> {
  // `demo` is the build for the website. In the app's own build this is left out.
  if ((import.meta.env.DEV || import.meta.env.MODE === "demo") && !isTauriRuntime()) {
    const demo = await import("./demo");
    return demo.createDemoBackend();
  }
  const tauri = await import("./tauri");
  return tauri.createTauriBackend();
}

const ready: Promise<Backend> = loadBackend();

async function call<T>(run: (backend: Backend) => Promise<T>): Promise<T> {
  const loaded = await ready;
  return run(loaded);
}

function on<Name extends keyof BackendEvents>(
  name: Name,
  handler: (payload: BackendEvents[Name]) => void,
): () => void {
  let active = true;
  let unsubscribe: (() => void) | null = null;
  void ready.then((loaded) => {
    if (!active) return;
    unsubscribe = loaded.on(name, (payload) => {
      if (active) handler(payload);
    });
  });
  return () => {
    active = false;
    unsubscribe?.();
    unsubscribe = null;
  };
}

/** The only backend the rest of the window sees. */
export const backend: Backend = {
  getInbox: () => call((b) => b.getInbox()),
  getPullRequest: (key) => call((b) => b.getPullRequest(key)),
  refreshPullRequest: (key) => call((b) => b.refreshPullRequest(key)),
  findPullRequest: (owner, repo, number) => call((b) => b.findPullRequest(owner, repo, number)),
  pageReady: () => call((b) => b.pageReady()),

  markSeen: (key, asks) => call((b) => b.markSeen(key, asks)),
  markAllSeen: (accountId) => call((b) => b.markAllSeen(accountId)),
  markDone: (key, asks) => call((b) => b.markDone(key, asks)),
  undoDone: (key, asks) => call((b) => b.undoDone(key, asks)),

  archive: (keys) => call((b) => b.archive(keys)),
  unarchive: (keys) => call((b) => b.unarchive(keys)),
  getArchive: () => call((b) => b.getArchive()),
  getActivity: () => call((b) => b.getActivity()),

  getSettings: () => call((b) => b.getSettings()),
  saveSettings: (settings) => call((b) => b.saveSettings(settings)),

  listAccounts: () => call((b) => b.listAccounts()),
  signIn: (target, onPrompt) => call((b) => b.signIn(target, onPrompt)),
  cancelSignIn: () => call((b) => b.cancelSignIn()),
  renameAccount: (accountId, label) => call((b) => b.renameAccount(accountId, label)),
  removeAccount: (accountId) => call((b) => b.removeAccount(accountId)),
  githubAccessUrl: () => call((b) => b.githubAccessUrl()),

  listRepositories: (accountId) => call((b) => b.listRepositories(accountId)),
  refreshRepositories: (accountId) => call((b) => b.refreshRepositories(accountId)),
  trackRepository: (accountId, owner, name, tracked) =>
    call((b) => b.trackRepository(accountId, owner, name, tracked)),

  getSyncStatus: () => call((b) => b.getSyncStatus()),
  syncNow: () => call((b) => b.syncNow()),

  getWorkStats: (accountId, span) => call((b) => b.getWorkStats(accountId, span)),
  loadHistory: (since) => call((b) => b.loadHistory(since)),
  getHistoryStatus: () => call((b) => b.getHistoryStatus()),

  getAtLogin: () => call((b) => b.getAtLogin()),
  setAtLogin: (on) => call((b) => b.setAtLogin(on)),
  openLoginSettings: () => call((b) => b.openLoginSettings()),

  getAppInfo: () => call((b) => b.getAppInfo()),
  checkForUpdate: () => call((b) => b.checkForUpdate()),
  installUpdate: () => call((b) => b.installUpdate()),

  openUrl: (url) => call((b) => b.openUrl(url)),
  setTheme: (theme) => call((b) => b.setTheme(theme)),

  on,
};
