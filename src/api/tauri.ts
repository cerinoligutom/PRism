import { Channel, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

import type { Backend, BackendEvents } from "./backend";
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

export function createTauriBackend(): Backend {
  return {
    getInbox: () => invoke<Inbox>("get_inbox"),
    getPullRequest: (key) => invoke<PullRequestDetail>("get_pull_request", { key }),
    refreshPullRequest: (key) => invoke<void>("refresh_pull_request", { key }),
    findPullRequest: (owner, repo, number) =>
      invoke<PullRequestKey | null>("find_pull_request", { owner, repo, number }),
    takeOpenRequest: () => invoke<OpenPullRequest | null>("take_open_request"),

    markSeen: (key, asks) => invoke<void>("mark_seen", { key, asks }),
    markAllSeen: () => invoke<void>("mark_all_seen"),
    markDone: (key, asks) => invoke<void>("mark_done", { key, asks }),
    undoDone: (key, asks) => invoke<void>("undo_done", { key, asks }),

    archive: (keys) => invoke<void>("archive", { keys }),
    unarchive: (keys) => invoke<void>("unarchive", { keys }),
    getArchive: () => invoke<Row[]>("get_archive"),
    getActivity: () => invoke<ActivityItem[]>("get_activity"),

    getSettings: () => invoke<Settings>("get_settings"),
    saveSettings: (settings) => invoke<Settings>("save_settings", { settings }),

    listAccounts: () => invoke<Account[]>("list_accounts"),
    signIn: (target: SignInTarget, onPrompt: (prompt: SignInPrompt) => void) => {
      const channel = new Channel<SignInPrompt>();
      channel.onmessage = onPrompt;
      return invoke<Account>("sign_in", { target, onPrompt: channel });
    },
    cancelSignIn: () => invoke<void>("cancel_sign_in"),
    renameAccount: (accountId, label) =>
      invoke<Account>("rename_account", { accountId, label }),
    removeAccount: (accountId) => invoke<void>("remove_account", { accountId }),
    githubAccessUrl: () => invoke<string>("github_access_url"),

    listRepositories: (accountId) =>
      invoke<Repository[]>("list_repositories", { accountId }),
    refreshRepositories: (accountId) =>
      invoke<Repository[]>("refresh_repositories", { accountId }),
    trackRepository: (accountId, owner, name, tracked) =>
      invoke<void>("track_repository", { accountId, owner, name, tracked }),

    getSyncStatus: () => invoke<SyncStatus[]>("get_sync_status"),
    syncNow: () => invoke<void>("sync_now"),

    getAppInfo: () => invoke<AppInfo>("get_app_info"),
    getNotificationPermission: () =>
      invoke<NotificationPermission>("get_notification_permission"),
    askNotificationPermission: () =>
      invoke<NotificationPermission>("ask_notification_permission"),
    checkForUpdate: () => invoke<Update | null>("check_for_update"),
    installUpdate: () => invoke<void>("install_update"),

    openUrl: (url) => invoke<void>("open_url", { url }),

    on<Name extends keyof BackendEvents>(
      name: Name,
      handler: (payload: BackendEvents[Name]) => void,
    ): () => void {
      let active = true;
      let stop: (() => void) | null = null;
      void listen<BackendEvents[Name]>(name, (event) => {
        if (active) handler(event.payload);
      })
        .then((unlisten) => {
          if (active) stop = unlisten;
          else unlisten();
        })
        .catch(() => undefined);
      return () => {
        active = false;
        stop?.();
        stop = null;
      };
    },
  };
}
