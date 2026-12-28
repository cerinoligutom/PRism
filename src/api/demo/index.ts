import type { Backend, BackendEvents } from "../backend";
import type {
  Account,
  AccountError,
  ActivityItem,
  AppInfo,
  Ask,
  AskKind,
  AtLogin,
  CommandError,
  HistoryStatus,
  Inbox,
  OpenPullRequest,
  PullRequestDetail,
  PullRequestKey,
  Repository,
  Row,
  Section,
  Settings,
  SignInPrompt,
  SignInTarget,
  SyncStatus,
  Update,
  WorkStats,
} from "../types";
import { buildDetail } from "./details";
import { DemoEvents } from "./events";
import {
  askId,
  checkedSettings,
  createDemoState,
  makeAccount,
  parseScenario,
  signalsInclude,
  waitingStatus,
  type DemoState,
  type ScenarioName,
} from "./scenarios";
import { historyStatuses, workStats } from "./work";
import { useToastStore } from "@/stores/toast";

export const DEMO_OPEN_MESSAGE = "In the app, this opens on GitHub.";

const CONVERSATION_KINDS: ReadonlySet<AskKind> = new Set([
  "mention",
  "reply",
  "thread",
  "comment",
  "follow_up",
]);

function liveNow(): number {
  return Math.floor(Date.now() / 1000);
}

function tick(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

function rejectCommand(error: CommandError): Promise<never> {
  return Promise.reject(error);
}

function rejectAccount(error: AccountError): Promise<never> {
  return Promise.reject(error);
}

function sameKey(a: PullRequestKey, b: PullRequestKey): boolean {
  return a.account_id === b.account_id && a.id === b.id;
}

function keyText(key: PullRequestKey): string {
  return `${key.account_id}:${key.id}`;
}

function findRow(state: DemoState, key: PullRequestKey): Row | null {
  return (
    state.rows.find((row) => sameKey(row.key, key)) ??
    state.archived.find((row) => sameKey(row.key, key)) ??
    null
  );
}

function syncMarks(state: DemoState): void {
  for (const row of [...state.rows, ...state.archived]) {
    for (const ask of row.asks) {
      const id = askId(row.key, ask.key);
      ask.is_new =
        state.unseen.has(id) &&
        !state.seen.has(id) &&
        signalsInclude(state.settings.signals, ask.kind);
    }
    row.is_new = row.asks.some((ask) => ask.is_new);
  }
}

function newCount(state: DemoState): number {
  return state.rows.filter((row) => row.is_new && !row.is_duplicate).length;
}

function sortedInboxRows(state: DemoState): Row[] {
  return state.rows
    .slice()
    .sort((a, b) => b.updated_at - a.updated_at)
    .map((row) => structuredClone(row));
}

function sortedArchiveRows(state: DemoState): Row[] {
  return state.archived
    .slice()
    .sort((a, b) => (b.archived_at ?? 0) - (a.archived_at ?? 0))
    .map((row) => structuredClone(row));
}

interface RemovedAsk {
  readonly ask: Ask;
  readonly index: number;
  readonly wasNew: boolean;
}

/** A thread doesn't need you any more once it's done, but it's still open. */
function moveThread(row: Row, ask: Ask, from: "needs_you" | "open", to: "needs_you" | "open"): void {
  if (ask.thread === null || row.threads[from] === 0) return;
  row.threads[from] -= 1;
  row.threads[to] += 1;
}

function activityItems(state: DemoState): ActivityItem[] {
  const items: ActivityItem[] = [];
  const addRow = (row: Row, over: boolean): void => {
    for (const ask of row.asks) {
      items.push({
        pull_request: structuredClone(row.key),
        owner: row.owner,
        repo: row.repo,
        number: row.number,
        title: row.title,
        base_branch: row.base_branch,
        ask: structuredClone(ask),
        state: over ? "over" : ask.is_new ? "new" : "seen",
      });
    }
  };
  for (const row of state.rows) addRow(row, false);
  for (const row of state.archived) addRow(row, true);
  items.sort((a, b) => b.ask.at - a.ask.at);
  return items.slice(0, 500);
}

function detectOs(): string {
  if (typeof navigator === "undefined") return "macos";
  const platform = `${navigator.platform} ${navigator.userAgent}`.toLowerCase();
  if (platform.includes("mac")) return "macos";
  if (platform.includes("win")) return "windows";
  return "linux";
}

export function createDemoBackend(scenarioOverride?: string | null): Backend {
  const queryScenario =
    typeof window === "undefined"
      ? null
      : new URLSearchParams(window.location.search).get("demo");
  const search =
    typeof window === "undefined" ? null : new URLSearchParams(window.location.search);
  const scenario: ScenarioName =
    parseScenario(scenarioOverride ?? queryScenario);
  // A little earlier than the page's own clock, or "4h" would show as "3h".
  const state = createDemoState(scenario, liveNow() - 2);
  const events = new DemoEvents();
  const removedAsks = new Map<string, RemovedAsk>();
  const sectionBeforeDone = new Map<string, Section | null>();
  let signInSession: { cancelled: boolean } | null = null;
  let releaseSignIn: (() => void) | null = null;
  const holdSignIn = search?.get("signin") === "wait";
  const declineSignIn = search?.get("signin") === "declined";
  const loginBlocked = search?.get("login") === "blocked";
  const demoUpdate = search?.has("update") === true;
  let loadedSince: number | null = null;
  const DEMO_UPDATE: Update = {
    version: "2.1.0",
    notes: "## Added\n\n- A faster first sync.\n- Clearer error messages when GitHub is offline.\n",
  };
  if (demoUpdate && typeof window !== "undefined") {
    window.setTimeout(() => events.emitUpdate(DEMO_UPDATE), 300);
  }
  const withdrawn = new Map<string, Row>();

  function commitInbox(): void {
    state.revision += 1;
    events.emitInbox(state.revision);
  }

  function emitSync(): void {
    events.emitSync(structuredClone(state.statuses));
  }

  async function signIn(
    target: SignInTarget,
    onPrompt: (prompt: SignInPrompt) => void,
  ): Promise<Account> {
    const session = { cancelled: false };
    if (signInSession !== null) signInSession.cancelled = true;
    signInSession = session;
    onPrompt({
      user_code: "PRSM-2345",
      verification_uri: "https://github.com/login/device",
    });
    await tick();
    if (declineSignIn) {
      if (signInSession === session) signInSession = null;
      return rejectAccount({ kind: "declined" });
    }
    if (holdSignIn) {
      await new Promise<void>((resolve) => {
        releaseSignIn = resolve;
      });
      releaseSignIn = null;
    }
    if (signInSession === session) signInSession = null;
    if (session.cancelled) return rejectAccount({ kind: "cancelled" });
    if (target.kind === "existing") {
      const existing = state.accounts.find((account) => account.id === target.account_id);
      if (existing === undefined) return rejectAccount({ kind: "not_found" });
      const now = liveNow();
      state.statuses = state.statuses.map((entry) =>
        entry.account_id === existing.id
          ? {
              ...entry,
              problem: null,
              last_synced_at: now,
              next_sync_at: now + (state.settings.sync_seconds || 60),
            }
          : entry,
      );
      emitSync();
      return structuredClone(existing);
    }
    const wantedLabel = target.label.trim();
    const login = wantedLabel.length === 0
      ? `account-${state.nextAccountId}`
      : wantedLabel.toLowerCase().replace(/[^a-z0-9-]+/g, "-");
    if (state.accounts.some((account) => account.login === login)) {
      return rejectAccount({
        kind: "already_connected",
        login,
        label: wantedLabel.length === 0 ? login : wantedLabel,
      });
    }
    const id = state.nextAccountId;
    state.nextAccountId += 1;
    const account = makeAccount(id, login, wantedLabel.length === 0 ? login : wantedLabel);
    state.accounts.push(account);
    state.statuses.push(waitingStatus(id, liveNow()));
    commitInbox();
    emitSync();
    return structuredClone(account);
  }

  async function removeAccount(accountId: number): Promise<void> {
    const index = state.accounts.findIndex((account) => account.id === accountId);
    if (index < 0) return rejectAccount({ kind: "not_found" });
    state.accounts.splice(index, 1);
    state.rows = state.rows.filter((row) => row.key.account_id !== accountId);
    state.archived = state.archived.filter((row) => row.key.account_id !== accountId);
    for (const key of Array.from(withdrawn.keys())) {
      if (key.startsWith(`${accountId}:`)) withdrawn.delete(key);
    }
    state.statuses = state.statuses.filter((entry) => entry.account_id !== accountId);
    commitInbox();
    emitSync();
  }

  async function renameAccount(accountId: number, label: string): Promise<Account> {
    const account = state.accounts.find((entry) => entry.id === accountId);
    if (account === undefined) return rejectAccount({ kind: "not_found" });
    const trimmed = label.trim();
    account.label = trimmed.length === 0 ? account.login : trimmed;
    return structuredClone(account);
  }

  async function trackRepository(
    accountId: number,
    owner: string,
    name: string,
    tracked: boolean,
  ): Promise<void> {
    if (!state.accounts.some((account) => account.id === accountId)) {
      return rejectAccount({ kind: "not_found" });
    }
    let repository = state.repositories.find(
      (entry) => entry.owner === owner && entry.name === name,
    );
    if (repository === undefined) {
      repository = { owner, name, is_private: false, is_tracked: tracked };
      state.repositories.push(repository);
    } else {
      repository.is_tracked = tracked;
    }
    for (const row of state.rows) {
      if (
        row.key.account_id === accountId &&
        row.owner === owner &&
        row.repo === name
      ) {
        row.lists.tracked = tracked;
      }
    }
    commitInbox();
  }

  async function markDone(key: PullRequestKey, asks: readonly string[]): Promise<void> {
    const row = findRow(state, key);
    if (row === null) return rejectCommand({ kind: "not_found" });
    let changed = false;
    for (const askKey of asks) {
      const index = row.asks.findIndex(
        (ask) => ask.key === askKey && CONVERSATION_KINDS.has(ask.kind),
      );
      if (index < 0) continue;
      const removed = row.asks.splice(index, 1)[0];
      if (removed === undefined) continue;
      const id = askId(row.key, removed.key);
      state.seen.add(id);
      removedAsks.set(id, { ask: removed, index, wasNew: removed.is_new });
      moveThread(row, removed, "needs_you", "open");
      changed = true;
    }
    if (changed && row.section === "needs_reply" && row.asks.length === 0) {
      sectionBeforeDone.set(keyText(row.key), row.section);
      row.section = row.is_yours ? "waiting" : null;
    }
    if (changed) {
      syncMarks(state);
      commitInbox();
    }
  }

  function doneConversations(row: Row): readonly Ask[] {
    return Array.from(removedAsks)
      .filter(([id]) => id.startsWith(askId(row.key, "")))
      .map(([, entry]) => ({ ...entry.ask, is_new: false }));
  }

  async function undoDone(key: PullRequestKey, asks: readonly string[]): Promise<void> {
    const row = findRow(state, key);
    if (row === null) return rejectCommand({ kind: "not_found" });
    let changed = false;
    for (const askKey of asks) {
      const id = askId(row.key, askKey);
      const entry = removedAsks.get(id);
      if (entry === undefined) continue;
      removedAsks.delete(id);
      const position = Math.min(entry.index, row.asks.length);
      row.asks.splice(position, 0, entry.ask);
      moveThread(row, entry.ask, "open", "needs_you");
      if (entry.wasNew) state.seen.delete(id);
      changed = true;
    }
    if (changed) {
      const previous = sectionBeforeDone.get(keyText(row.key));
      if (previous !== undefined) {
        row.section = previous;
        sectionBeforeDone.delete(keyText(row.key));
      }
      syncMarks(state);
      commitInbox();
    }
  }

  async function archive(keys: readonly PullRequestKey[]): Promise<void> {
    let changed = false;
    const now = liveNow();
    for (const key of keys) {
      const index = state.rows.findIndex((row) => sameKey(row.key, key));
      if (index >= 0) {
        const [removed] = state.rows.splice(index, 1);
        if (removed === undefined) continue;
        removed.archived_at = now;
        state.archived.unshift(removed);
        changed = true;
        continue;
      }
      const stored = withdrawn.get(`${key.account_id}:${key.id}`);
      if (stored !== undefined) {
        withdrawn.delete(`${key.account_id}:${key.id}`);
        stored.archived_at = now;
        state.archived.unshift(stored);
        changed = true;
      }
    }
    if (changed) {
      syncMarks(state);
      commitInbox();
    }
  }

  async function unarchive(keys: readonly PullRequestKey[]): Promise<void> {
    let changed = false;
    for (const key of keys) {
      const index = state.archived.findIndex((row) => sameKey(row.key, key));
      if (index < 0) continue;
      const [restored] = state.archived.splice(index, 1);
      if (restored === undefined) continue;
      restored.archived_at = null;
      if (restored.state === "open") {
        state.rows.push(restored);
      } else {
        withdrawn.set(`${key.account_id}:${key.id}`, restored);
      }
      changed = true;
    }
    if (changed) {
      syncMarks(state);
      commitInbox();
    }
  }

  const backend: Backend = {
    async getInbox(): Promise<Inbox> {
      syncMarks(state);
      return {
        revision: state.revision,
        rows: sortedInboxRows(state),
        new_count: newCount(state),
      };
    },

    async getPullRequest(key): Promise<PullRequestDetail> {
      const row = findRow(state, key);
      if (row === null) return rejectCommand({ kind: "not_found" });
      syncMarks(state);
      return buildDetail(structuredClone(row), state.now, doneConversations(row));
    },

    async refreshPullRequest(key): Promise<void> {
      if (findRow(state, key) === null) return rejectCommand({ kind: "not_found" });
      commitInbox();
    },

    async findPullRequest(owner, repo, number): Promise<PullRequestKey | null> {
      const needle = `${owner}/${repo}`.toLowerCase();
      const found = [...state.rows, ...state.archived].find(
        (row) =>
          `${row.owner}/${row.repo}`.toLowerCase() === needle && row.number === number,
      );
      return found === undefined ? null : structuredClone(found.key);
    },

    async pageReady(): Promise<OpenPullRequest | null> {
      const pending = state.pendingOpen;
      state.pendingOpen = null;
      return pending === null ? null : structuredClone(pending);
    },

    async markSeen(key, asks): Promise<void> {
      const row = findRow(state, key);
      if (row === null) return rejectCommand({ kind: "not_found" });
      for (const askKey of asks) state.seen.add(askId(key, askKey));
      syncMarks(state);
      commitInbox();
    },

    async markAllSeen(accountId: number | null): Promise<void> {
      for (const row of [...state.rows, ...state.archived]) {
        if (accountId !== null && row.key.account_id !== accountId) continue;
        for (const ask of row.asks) state.seen.add(askId(row.key, ask.key));
      }
      syncMarks(state);
      commitInbox();
    },

    markDone,
    undoDone,

    archive,
    unarchive,

    async getArchive(): Promise<Row[]> {
      syncMarks(state);
      return sortedArchiveRows(state);
    },

    async getActivity(): Promise<ActivityItem[]> {
      syncMarks(state);
      return structuredClone(activityItems(state));
    },

    async getSettings(): Promise<Settings> {
      return structuredClone(state.settings);
    },

    async saveSettings(settings): Promise<Settings> {
      state.settings = checkedSettings(structuredClone(settings));
      syncMarks(state);
      commitInbox();
      return structuredClone(state.settings);
    },

    async listAccounts(): Promise<Account[]> {
      return structuredClone(state.accounts);
    },

    signIn,
    async cancelSignIn(): Promise<void> {
      if (signInSession !== null) signInSession.cancelled = true;
      releaseSignIn?.();
    },
    renameAccount,
    removeAccount,
    async githubAccessUrl(): Promise<string> {
      return "https://github.com/settings/applications";
    },

    async listRepositories(accountId): Promise<Repository[]> {
      if (!state.accounts.some((account) => account.id === accountId)) {
        return rejectAccount({ kind: "not_found" });
      }
      return structuredClone(state.repositories);
    },

    async refreshRepositories(accountId): Promise<Repository[]> {
      if (!state.accounts.some((account) => account.id === accountId)) {
        return rejectAccount({ kind: "not_found" });
      }
      return structuredClone(state.repositories);
    },

    trackRepository,

    async getSyncStatus(): Promise<SyncStatus[]> {
      return structuredClone(state.statuses);
    },

    async syncNow(): Promise<void> {
      if (state.statuses.length === 0) return;
      state.statuses = state.statuses.map((entry) => ({
        ...entry,
        phase: "syncing",
      }));
      emitSync();
      await tick();
      const now = liveNow();
      state.statuses = state.statuses.map((entry) => ({
        ...entry,
        phase: "waiting",
        last_synced_at: now,
        next_sync_at: now + (state.settings.sync_seconds || 60),
        progress: null,
        problem: null,
        unreadable: [],
      }));
      emitSync();
      commitInbox();
    },

    async getWorkStats(accountId, span): Promise<WorkStats> {
      return structuredClone(workStats(state, accountId, span));
    },

    async loadHistory(since): Promise<void> {
      loadedSince = loadedSince === null ? since : Math.min(loadedSince, since);
      await tick();
      events.emitHistory(historyStatuses(state, loadedSince));
    },

    async getHistoryStatus(): Promise<HistoryStatus[]> {
      return historyStatuses(state, loadedSince);
    },

    async getAtLogin(): Promise<AtLogin> {
      return state.atLogin;
    },

    async setAtLogin(on): Promise<AtLogin> {
      if (!on) state.atLogin = "off";
      else state.atLogin = loginBlocked ? "blocked" : "on";
      return state.atLogin;
    },

    async openLoginSettings(): Promise<void> {
      return undefined;
    },

    async getAppInfo(): Promise<AppInfo> {
      return {
        version: "2.0.0",
        commit: "8f2c1d9",
        built_at: "2026-12-24T09:00:00Z",
        os: detectOs(),
        arch: "arm64",
      };
    },

    async checkForUpdate(): Promise<Update | null> {
      return demoUpdate ? structuredClone(DEMO_UPDATE) : null;
    },

    async installUpdate(): Promise<void> {
      return undefined;
    },

    async openUrl(url): Promise<void> {
      // The live demo runs on the website, where every pull request is made up.
      if (import.meta.env.MODE === "demo") {
        useToastStore().show(DEMO_OPEN_MESSAGE);
        return;
      }
      if (typeof window !== "undefined" && typeof window.open === "function") {
        window.open(url, "_blank", "noopener");
      }
    },

    async setTheme(_theme: "system" | "light" | "dark"): Promise<void> {
      return undefined;
    },

    on<Name extends keyof BackendEvents>(
      name: Name,
      handler: (payload: BackendEvents[Name]) => void,
    ): () => void {
      return events.on(name, handler);
    },
  };

  return backend;
}
