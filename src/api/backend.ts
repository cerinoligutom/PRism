/**
 * Everything the window can ask the app for. `tauri.ts` implements it with
 * commands, and `demo/` with made-up data, so the interface also runs in a
 * normal browser while developing.
 *
 * Each method is a Tauri command of the same name in snake case. The Rust side
 * is `src-tauri/src/commands.rs`.
 */
import type {
  Account,
  ActivityItem,
  AppInfo,
  AtLogin,
  HistoryStatus,
  Inbox,
  OpenPullRequest,
  PullRequestDetail,
  PullRequestKey,
  Repository,
  Row,
  Settings,
  SignInPrompt,
  SignInTarget,
  SyncStatus,
  Update,
  WorkSpan,
  WorkStats,
} from "./types";

export interface Backend {
  /** Every open pull request that isn't archived, already sorted into sections. */
  getInbox(): Promise<Inbox>;
  /** From what is stored, so it's there at once. Rejects with `not_found`. */
  getPullRequest(key: PullRequestKey): Promise<PullRequestDetail>;
  /** Fetches one pull request from GitHub now. `inbox-changed` follows if it's different. */
  refreshPullRequest(key: PullRequestKey): Promise<void>;
  /** Finds a pull request by its address, for a link to one in a comment. */
  findPullRequest(owner: string, repo: string, number: number): Promise<PullRequestKey | null>;
  /**
   * Tells the app that the page has its first content and listens for events.
   * Shows the window, and answers with the pull request that a link or a
   * notification asked for before that.
   */
  pageReady(): Promise<OpenPullRequest | null>;

  /** Removes the dot from these asks. They stay in the list. */
  markSeen(key: PullRequestKey, asks: readonly string[]): Promise<void>;
  /** Removes the dot from every ask, or from those of one account. */
  markAllSeen(accountId: number | null): Promise<void>;
  /** Removes these asks until something newer happens. Only for conversations. */
  markDone(key: PullRequestKey, asks: readonly string[]): Promise<void>;
  undoDone(key: PullRequestKey, asks: readonly string[]): Promise<void>;

  archive(keys: readonly PullRequestKey[]): Promise<void>;
  unarchive(keys: readonly PullRequestKey[]): Promise<void>;
  /** Most recently archived first. */
  getArchive(): Promise<Row[]>;
  /** Most recent first, at most 500. */
  getActivity(): Promise<ActivityItem[]>;

  getSettings(): Promise<Settings>;
  /** Saves the whole document and returns it with everything in range. */
  saveSettings(settings: Settings): Promise<Settings>;

  /** Rejects with an `AccountError`, like the other methods for accounts. */
  listAccounts(): Promise<Account[]>;
  /** Stays pending until the person approves or declines the code on GitHub. */
  signIn(target: SignInTarget, onPrompt: (prompt: SignInPrompt) => void): Promise<Account>;
  cancelSignIn(): Promise<void>;
  renameAccount(accountId: number, label: string): Promise<Account>;
  removeAccount(accountId: number): Promise<void>;
  /** The page on GitHub where the person reviews what PRism can access. */
  githubAccessUrl(): Promise<string>;

  /** From what is stored. Empty until they were fetched once. */
  listRepositories(accountId: number): Promise<Repository[]>;
  refreshRepositories(accountId: number): Promise<Repository[]>;
  trackRepository(
    accountId: number,
    owner: string,
    name: string,
    tracked: boolean,
  ): Promise<void>;

  /** One for each account. */
  getSyncStatus(): Promise<SyncStatus[]>;
  syncNow(): Promise<void>;

  /** Your own work in that time, in all accounts or in one. From what is stored. */
  getWorkStats(accountId: number | null, span: WorkSpan): Promise<WorkStats>;
  /**
   * Loads what's missing of your past pull requests since then, for every
   * account, and what changed in the others. Answers at once. `history-changed`
   * follows while it loads.
   */
  loadHistory(since: number): Promise<void>;
  /** One for each account. */
  getHistoryStatus(): Promise<HistoryStatus[]>;

  /** Whether PRism opens when the person logs in. The system keeps this setting. */
  getAtLogin(): Promise<AtLogin>;
  /** Answers with what the system made of it. */
  setAtLogin(on: boolean): Promise<AtLogin>;
  /** Opens the page of the system's settings where a blocked PRism is allowed. */
  openLoginSettings(): Promise<void>;

  getAppInfo(): Promise<AppInfo>;
  checkForUpdate(): Promise<Update | null>;
  /** Downloads and installs the update, then restarts PRism. */
  installUpdate(): Promise<void>;

  /** Opens a web page in the browser. */
  openUrl(url: string): Promise<void>;

  /** Makes the title bar match the theme chosen in PRism. */
  setTheme(theme: "system" | "light" | "dark"): Promise<void>;

  /** Calls `handler` for every event until the returned function is called. */
  on<Name extends keyof BackendEvents>(
    name: Name,
    handler: (payload: BackendEvents[Name]) => void,
  ): () => void;
}

export interface BackendEvents {
  /** Anything in the inbox, the archive or the activity changed. */
  "inbox-changed": { readonly revision: number };
  "sync-changed": readonly SyncStatus[];
  /** More of your past pull requests is there, or loading them ended. */
  "history-changed": readonly HistoryStatus[];
  /** Someone clicked a notification, or followed a `prism://` link. */
  "open-pull-request": OpenPullRequest;
  "update-available": Update;
}
