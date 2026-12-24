import { describe, expect, it } from "vitest";

import type { AskKind, CheckState, Section, Status, WaitingKind } from "../types";
import { createDemoBackend } from "./index";

const DEFAULT_ASK_KINDS: readonly AskKind[] = [
  "mention",
  "reply",
  "thread",
  "comment",
  "follow_up",
  "review_requested",
  "review_again",
  "unsubmitted_review",
  "team_review",
  "changes_requested",
  "checks_failed",
  "conflicts",
  "behind",
  "blocked",
  "ready",
];

const DEFAULT_WAITING_KINDS: readonly WaitingKind[] = [
  "review",
  "nobody_asked",
  "checks",
  "auto_merge",
  "maintainer",
  "queue",
  "author",
];

const DEFAULT_SECTIONS: readonly Section[] = [
  "needs_reply",
  "needs_review",
  "needs_action",
  "ready_to_merge",
  "team_review",
  "waiting",
  "drafts",
  "merging",
];

const DEFAULT_STATUSES: readonly Status[] = [
  "draft",
  "in_review",
  "changes_requested",
  "approved",
  "queued",
  "merged",
  "closed",
];

const DEFAULT_CHECK_STATES: readonly CheckState[] = ["none", "running", "passed", "failed"];

describe("demo scenarios", () => {
  it("loads every scenario without throwing", async () => {
    const names = [
      "default",
      "empty",
      "quiet",
      "new",
      "first-sync",
      "offline",
      "signed-out",
      "limited",
      "two-accounts",
      "many",
    ];
    for (const name of names) {
      const backend = createDemoBackend(name);
      expect(Array.isArray((await backend.getInbox()).rows)).toBe(true);
      expect(Array.isArray(await backend.getSyncStatus())).toBe(true);
      expect(Array.isArray(await backend.listAccounts())).toBe(true);
      expect((await backend.getSettings()).sections).toHaveLength(8);
    }
  });

  it("covers every section, ask, waiting kind, status and check state by default", async () => {
    const backend = createDemoBackend("default");
    const inbox = await backend.getInbox();
    const rows = inbox.rows;
    expect(new Set(rows.map((row) => row.section).filter((section) => section !== null))).toEqual(
      new Set(DEFAULT_SECTIONS),
    );
    const asks = rows.flatMap((row) => row.asks);
    expect(new Set(asks.map((ask) => ask.kind))).toEqual(new Set(DEFAULT_ASK_KINDS));
    const waitings = rows.flatMap((row) => row.waiting);
    expect(new Set(waitings.map((waiting) => waiting.kind))).toEqual(
      new Set(DEFAULT_WAITING_KINDS),
    );
    const archived = await backend.getArchive();
    expect(new Set(rows.map((row) => row.state))).toEqual(new Set(["open"]));
    expect(new Set([...rows, ...archived].map((row) => row.status))).toEqual(
      new Set(DEFAULT_STATUSES),
    );
    expect(new Set([...rows, ...archived].map((row) => row.checks.state))).toEqual(
      new Set(DEFAULT_CHECK_STATES),
    );
    expect(new Set(archived.map((row) => row.state))).toEqual(
      new Set(["merged", "closed"]),
    );
    expect(rows.map((row) => row.title)).toContain("Cache GraphQL answers by cursor pair");
    expect(rows.map((row) => row.title)).toContain("Remember the `columnWidths`");
    expect(inbox.new_count).toBeGreaterThan(0);
  });

  it("gives no row a label that its reviewers contradict", async () => {
    const { rows } = await createDemoBackend("default").getInbox();
    const reviewed = rows.filter(
      (row) => row.state === "open" && row.status !== "draft" && row.status !== "queued",
    );
    const contradicted = reviewed.filter((row) => {
      const verdicts = row.reviewers.map((state) => state.progress);
      const wantsChanges = verdicts.includes("changes_requested");
      if (row.status === "changes_requested" || wantsChanges) {
        return !(row.status === "changes_requested" && wantsChanges);
      }
      if (row.status === "approved") return !verdicts.includes("approved");
      return (
        verdicts.length > 0 &&
        verdicts.every((verdict) => verdict === "approved") &&
        !row.waiting.some((item) => item.kind === "review")
      );
    });
    expect(contradicted.map((row) => row.title)).toEqual([]);
  });

  it("gives every row a detail that fits it", async () => {
    const backend = createDemoBackend("default");
    const inbox = await backend.getInbox();
    const richRow = inbox.rows.find((row) => row.number === 482);
    const quietRow = inbox.rows.find((row) => row.number === 66);
    expect(richRow).toBeDefined();
    expect(quietRow).toBeDefined();
    if (richRow === undefined || quietRow === undefined) return;
    const rich = await backend.getPullRequest(richRow.key);
    expect(rich.row.title).toBe(richRow.title);
    expect(rich.threads.length).toBeGreaterThan(0);
    expect(rich.threads[0]?.comments.length).toBeGreaterThan(0);
    expect(rich.checks).toHaveLength(12);
    expect(rich.events.length).toBeGreaterThan(0);
    expect(rich.stats.threads).toBe(12);
    const quiet = await backend.getPullRequest(quietRow.key);
    expect(quiet.threads).toEqual([]);
    expect(quiet.stream).toEqual([]);
    expect(quiet.checks).toHaveLength(30);
    expect(quiet.events.length).toBeGreaterThan(0);
    await expect(
      backend.getPullRequest({ account_id: 1, id: "missing" }),
    ).rejects.toEqual({ kind: "not_found" });
  });

  it("handles scenario specific states", async () => {
    const empty = createDemoBackend("empty");
    expect((await empty.getInbox()).rows).toEqual([]);

    const quiet = createDemoBackend("quiet");
    const quietRows = (await quiet.getInbox()).rows;
    expect(quietRows.length).toBeGreaterThan(0);
    expect(quietRows.every((row) => row.section === "waiting")).toBe(true);

    const fresh = createDemoBackend("new");
    expect(await fresh.listAccounts()).toEqual([]);
    expect((await fresh.getSyncStatus()).length).toBe(0);

    const firstSync = createDemoBackend("first-sync");
    expect((await firstSync.getSyncStatus())[0]).toMatchObject({
      phase: "syncing",
      progress: { done: 12, total: 30 },
    });
    expect((await firstSync.getInbox()).rows).toEqual([]);

    const offline = createDemoBackend("offline");
    expect((await offline.getSyncStatus())[0]?.problem).toBe("offline");

    const signedOut = createDemoBackend("signed-out");
    expect((await signedOut.getSyncStatus())[0]?.problem).toBe("signed_out");
    expect((await signedOut.listAccounts())[0]?.login).toBe("ada");

    const limited = createDemoBackend("limited");
    const limitedStatus = (await limited.getSyncStatus())[0];
    expect(limitedStatus?.problem).toBe("rate_limited");
    expect(limitedStatus?.budget?.resets_at).toBeGreaterThan(0);
  });

  it("keeps one pull request in both accounts with a duplicate flag", async () => {
    const backend = createDemoBackend("two-accounts");
    const accounts = await backend.listAccounts();
    expect(accounts.map((account) => account.id)).toEqual([1, 2]);
    const rows = (await backend.getInbox()).rows;
    const shared = rows.filter((row) => row.owner === "acme" && row.repo === "web" && row.number === 482);
    expect(shared).toHaveLength(2);
    expect(shared.filter((row) => row.is_duplicate)).toHaveLength(1);
  });

  it("generates 500 rows the same way every time", async () => {
    const first = createDemoBackend("many");
    const second = createDemoBackend("many");
    const rowsA = (await first.getInbox()).rows;
    const rowsB = (await second.getInbox()).rows;
    expect(rowsA).toHaveLength(500);
    expect(rowsB).toHaveLength(500);
    expect(rowsA.map((row) => row.key.id)).toEqual(rowsB.map((row) => row.key.id));
    expect(rowsA.map((row) => row.title)).toEqual(rowsB.map((row) => row.title));
    expect(new Set(rowsA.map((row) => row.key.id)).size).toBe(500);
  });
});

describe("demo behaviour", () => {
  it("marks asks seen and emits inbox-changed", async () => {
    const backend = createDemoBackend("default");
    const events: number[] = [];
    backend.on("inbox-changed", (payload) => events.push(payload.revision));
    const first = await backend.getInbox();
    const row = first.rows.find((item) => item.number === 482);
    const ask = row?.asks.find((item) => item.kind === "reply");
    expect(row).toBeDefined();
    expect(ask?.is_new).toBe(true);
    if (row === undefined || ask === undefined) return;
    await backend.markSeen(row.key, [ask.key]);
    const second = await backend.getInbox();
    expect(second.revision).toBeGreaterThan(first.revision);
    expect(events.length).toBeGreaterThan(0);
    const updated = second.rows.find((item) => item.number === 482);
    expect(updated?.asks.find((item) => item.key === ask.key)?.is_new).toBe(false);
    expect(updated?.is_new).toBe(true);
    await backend.markAllSeen(null);
    expect((await backend.getInbox()).new_count).toBe(0);
  });

  it("marks all asks seen for one account only", async () => {
    const backend = createDemoBackend("two-accounts");
    const before = await backend.getInbox();
    expect(
      before.rows.some(
        (row) => row.key.account_id === 2 && row.asks.some((ask) => ask.is_new),
      ),
    ).toBe(true);
    expect(
      before.rows.some(
        (row) => row.key.account_id === 1 && row.asks.some((ask) => ask.is_new),
      ),
    ).toBe(true);

    await backend.markAllSeen(2);

    const after = await backend.getInbox();
    expect(
      after.rows
        .filter((row) => row.key.account_id === 2)
        .every((row) => row.asks.every((ask) => !ask.is_new)),
    ).toBe(true);
    expect(
      after.rows.some(
        (row) => row.key.account_id === 1 && row.asks.some((ask) => ask.is_new),
      ),
    ).toBe(true);
  });

  it("ignores native window theme changes in the demo", async () => {
    const backend = createDemoBackend("default");
    await expect(backend.setTheme("dark")).resolves.toBeUndefined();
  });

  it("marks conversations done and undoes them", async () => {
    const backend = createDemoBackend("default");
    const first = await backend.getInbox();
    const row = first.rows.find((item) => item.number === 482);
    const ask = row?.asks.find((item) => item.kind === "reply");
    if (row === undefined || ask === undefined) throw new Error("missing fixture");
    await backend.markDone(row.key, [ask.key]);
    const after = (await backend.getInbox()).rows.find((item) => item.number === 482);
    expect(after?.asks.some((item) => item.key === ask.key)).toBe(false);
    expect(after?.threads).toEqual({ needs_you: 2, open: 3, resolved: 7 });
    await backend.undoDone(row.key, [ask.key]);
    const restored = (await backend.getInbox()).rows.find((item) => item.number === 482);
    expect(restored?.asks.some((item) => item.key === ask.key)).toBe(true);
    expect(restored?.threads).toEqual({ needs_you: 3, open: 2, resolved: 7 });
  });

  it("keeps a comment in the discussion once it's done", async () => {
    const backend = createDemoBackend("default");
    const row = (await backend.getInbox()).rows.find((item) => item.number === 1195);
    const ask = row?.asks.find((item) => item.kind === "comment");
    if (row === undefined || ask === undefined) throw new Error("missing fixture");
    const before = await backend.getPullRequest(row.key);
    await backend.markDone(row.key, [ask.key]);
    const after = await backend.getPullRequest(row.key);
    expect(after.stream.map((entry) => entry.comment.id)).toEqual(
      before.stream.map((entry) => entry.comment.id),
    );
  });

  it("archives and unarchives rows", async () => {
    const backend = createDemoBackend("default");
    const row = (await backend.getInbox()).rows.find((item) => item.number === 482);
    if (row === undefined) throw new Error("missing fixture");
    await backend.archive([row.key]);
    expect((await backend.getInbox()).rows.some((item) => item.key.id === row.key.id)).toBe(false);
    const archived = await backend.getArchive();
    expect(archived[0]?.key.id).toBe(row.key.id);
    expect(archived[0]?.archived_at).not.toBeNull();
    await backend.unarchive([row.key]);
    expect((await backend.getInbox()).rows.some((item) => item.key.id === row.key.id)).toBe(true);
    expect(
      (await backend.getArchive()).some((item) => item.key.id === row.key.id),
    ).toBe(false);
  });

  it("takes a merged row out of the archive without putting it in the inbox", async () => {
    const backend = createDemoBackend("default");
    const archived = await backend.getArchive();
    const merged = archived.find((row) => row.state === "merged");
    if (merged === undefined) throw new Error("missing archived row");
    await backend.unarchive([merged.key]);
    expect((await backend.getArchive()).some((row) => row.key.id === merged.key.id)).toBe(false);
    expect((await backend.getInbox()).rows.some((row) => row.key.id === merged.key.id)).toBe(false);
    await backend.archive([merged.key]);
    expect((await backend.getArchive()).some((row) => row.key.id === merged.key.id)).toBe(true);
  });

  it("checks and saves settings, including dot signals", async () => {
    const backend = createDemoBackend("default");
    const settings = await backend.getSettings();
    const saved = await backend.saveSettings({
      ...settings,
      recent_days: 900,
      sync_seconds: 1,
      sections: [{ section: "drafts", visible: false }],
      signals: { ...settings.signals, conversations: false },
    });
    expect(saved.recent_days).toBe(365);
    expect(saved.sync_seconds).toBe(30);
    expect(saved.sections).toHaveLength(8);
    expect(saved.sections[0]).toEqual({ section: "drafts", visible: false });
    expect((await backend.getSettings()).signals.conversations).toBe(false);
    const inbox = await backend.getInbox();
    const conversationAsks = inbox.rows
      .flatMap((row) => row.asks)
      .filter((ask) => ["mention", "reply", "thread", "comment", "follow_up"].includes(ask.kind));
    expect(conversationAsks.every((ask) => !ask.is_new)).toBe(true);
  });

  it("tracks repositories and changes rows in that repository", async () => {
    const backend = createDemoBackend("default");
    const events: number[] = [];
    backend.on("inbox-changed", (payload) => events.push(payload.revision));
    await backend.trackRepository(1, "acme", "dashboard", true);
    const repositories = await backend.listRepositories(1);
    expect(repositories.find((repo) => repo.name === "dashboard")?.is_tracked).toBe(true);
    const rows = (await backend.getInbox()).rows.filter(
      (row) => row.owner === "acme" && row.repo === "dashboard",
    );
    expect(rows.every((row) => row.lists.tracked)).toBe(true);
    expect(events.length).toBeGreaterThan(0);
  });

  it("signs in, cancels and removes accounts", async () => {
    const backend = createDemoBackend("new");
    const prompts: Array<{ user_code: string; verification_uri: string }> = [];
    const cancelled = backend.signIn({ kind: "new", label: "Ada" }, (prompt) => prompts.push(prompt));
    await backend.cancelSignIn();
    await expect(cancelled).rejects.toEqual({ kind: "cancelled" });
    expect(prompts[0]?.user_code.length).toBeGreaterThan(0);
    expect(prompts[0]?.verification_uri).toContain("github.com");

    const account = await backend.signIn({ kind: "new", label: "Ada" }, () => undefined);
    expect(account.login).toBe("ada");
    expect((await backend.listAccounts()).map((item) => item.login)).toEqual(["ada"]);
    expect((await backend.getSyncStatus()).length).toBe(1);
    await backend.renameAccount(account.id, "Work");
    expect((await backend.listAccounts())[0]?.label).toBe("Work");
    await backend.removeAccount(account.id);
    expect(await backend.listAccounts()).toEqual([]);
    await expect(backend.removeAccount(999)).rejects.toEqual({ kind: "not_found" });
  });

  it("signing in again clears a signed-out problem", async () => {
    const backend = createDemoBackend("signed-out");
    const syncEvents: number[] = [];
    backend.on("sync-changed", (statuses) => syncEvents.push(statuses.length));
    const account = (await backend.listAccounts())[0];
    if (account === undefined) throw new Error("missing account");
    await backend.signIn({ kind: "existing", account_id: account.id }, () => undefined);
    expect((await backend.getSyncStatus())[0]?.problem).toBeNull();
    expect(syncEvents.length).toBeGreaterThan(0);
  });

  it("syncs now and reports sync changes", async () => {
    const backend = createDemoBackend("offline");
    const syncEvents: number[] = [];
    backend.on("sync-changed", (statuses) => {
      syncEvents.push(statuses.filter((status) => status.problem !== null).length);
    });
    await backend.syncNow();
    expect((await backend.getSyncStatus())[0]?.problem).toBeNull();
    expect(syncEvents.length).toBeGreaterThanOrEqual(2);
    expect(syncEvents.at(-1)).toBe(0);
  });

  it("finds pull requests and reads activity", async () => {
    const backend = createDemoBackend("default");
    const key = await backend.findPullRequest("acme", "web", 482);
    expect(key?.id).toBe("PR_kwDO_mock_482");
    expect(await backend.findPullRequest("acme", "web", 9999)).toBeNull();
    const activity = await backend.getActivity();
    expect(activity.length).toBeGreaterThan(0);
    expect(activity.length).toBeLessThanOrEqual(500);
    expect(activity[0]?.ask.at).toBeGreaterThanOrEqual(activity.at(-1)?.ask.at ?? 0);
    const hasRun = activity.some((item, index) => {
      const previous = activity[index - 1];
      return (
        previous !== undefined &&
        previous.pull_request.account_id === item.pull_request.account_id &&
        previous.pull_request.id === item.pull_request.id
      );
    });
    expect(hasRun).toBe(true);
    expect(activity.some((item) => item.base_branch === "main")).toBe(true);
    expect(await backend.pageReady()).toBeNull();
  });
});
