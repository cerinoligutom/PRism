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
  Inbox,
  NotificationPermission,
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
   * What a notification or a `prism://` link asked for before the window was
   * ready to listen. Null if nothing did, and after it was asked for once.
   */
  takeOpenRequest(): Promise<OpenPullRequest | null>;

  /** Removes the dot from these asks. They stay in the list. */
  markSeen(key: PullRequestKey, asks: readonly string[]): Promise<void>;
  /** Removes the dot from every ask. */
  markAllSeen(): Promise<void>;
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

  getAppInfo(): Promise<AppInfo>;
  getNotificationPermission(): Promise<NotificationPermission>;
  /** Shows the system's own question if it wasn't answered yet. */
  askNotificationPermission(): Promise<NotificationPermission>;
  checkForUpdate(): Promise<Update | null>;
  /** Downloads and installs the update, then restarts PRism. */
  installUpdate(): Promise<void>;

  /** Opens a web page in the browser. */
  openUrl(url: string): Promise<void>;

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
  /** Someone clicked a notification, or followed a `prism://` link. */
  "open-pull-request": OpenPullRequest;
  "update-available": Update;
}
