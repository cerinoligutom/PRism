import type { Row, Section, Status } from "../types";
import { BACKEND, DOCS } from "./labels";
import { needsYouRows } from "./needsYouRows";
import { PEOPLE, reviewerOf, reviewerState } from "./people";
import { DAY, HOUR, makeRow, type RowSeed } from "./rowBuilder";
import { draftAndOpenInvolvedRows, waitingRows } from "./waitingRows";

export function defaultArchiveRows(now: number, accountId: number): Row[] {
  const seeds: RowSeed[] = [
    {
      archivedAt: now - 2 * DAY,
      id: "PR_kwDO_mock_450",
      accountId,
      owner: "acme",
      repo: "web",
      number: 450,
      title: "Add the release notes script",
      author: PEOPLE.you,
      isYours: true,
      section: null,
      state: "merged",
      status: "merged",
      statusSince: now - 5 * DAY,
      updatedAt: now - 5 * DAY,
      openedAt: now - 8 * DAY,
      closedAt: now - 5 * DAY,
      additions: 82,
      deletions: 10,
      changedFiles: 3,
      reviewers: [reviewerState(reviewerOf("chi"), "approved", now - 6 * DAY)],
      checks: { state: "passed", total: 8, passed: 8, failed: 0, running: 0 },
      labels: [DOCS],
      headBranch: "release/notes-script",
      lists: { authored: true, involved: true },
    },
    {
      archivedAt: now - DAY,
      id: "PR_kwDO_mock_1150",
      accountId,
      owner: "acme",
      repo: "api",
      number: 1150,
      title: "Drop the legacy webhook routes",
      author: PEOPLE.you,
      isYours: true,
      section: null,
      state: "closed",
      status: "closed",
      statusSince: now - 4 * DAY,
      updatedAt: now - 4 * DAY,
      openedAt: now - 9 * DAY,
      closedAt: now - 4 * DAY,
      additions: 0,
      deletions: 310,
      changedFiles: 8,
      reviewers: [],
      checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
      headBranch: "webhooks/remove-legacy",
      lists: { authored: true, involved: true },
    },
  ];
  return seeds.map((seed) => makeRow(seed));
}

export function defaultRows(now: number, accountId: number): Row[] {
  const seeds: RowSeed[] = [
    ...needsYouRows(now, accountId),
    ...waitingRows(now, accountId),
    ...draftAndOpenInvolvedRows(now, accountId),
  ];
  return seeds.map((seed) => makeRow(seed));
}

export function plainRowBase(
  now: number,
  accountId: number,
  index: number,
): RowSeed {
  const sections: Section[] = [
    "needs_reply",
    "needs_review",
    "needs_action",
    "ready_to_merge",
    "team_review",
    "waiting",
    "drafts",
    "merging",
  ];
  const statuses: Status[] = [
    "in_review",
    "changes_requested",
    "approved",
    "draft",
    "queued",
    "in_review",
    "in_review",
    "approved",
  ];
  const section = sections[index % sections.length] ?? "waiting";
  const status = statuses[index % statuses.length] ?? "in_review";
  const owner = "acme";
  const repo = ["web", "api", "dashboard", "docs", "importer"][index % 5] ?? "web";
  const author = [PEOPLE.you, PEOPLE.ada, PEOPLE.ben, PEOPLE.chi, PEOPLE.dana][index % 5] ?? PEOPLE.you;
  return {
    id: `PR_many_${index}`,
    accountId,
    owner,
    repo,
    number: 1000 + index,
    title: `Refactor part ${index + 1} of the ${repo} pipeline`,
    author,
    isYours: author.login === "you",
    section,
    state: "open",
    status,
    statusSince: now - (index + 1) * 3 * HOUR,
    updatedAt: now - (index % 29) * DAY - (index % 24) * HOUR,
    openedAt: now - (index + 2) * DAY,
    additions: index * 7,
    deletions: index * 3,
    changedFiles: (index % 12) + 1,
    comments: index % 9,
    threads: {
      needs_you: section === "needs_reply" ? 1 : 0,
      open: index % 4,
      resolved: index % 6,
    },
    checks: {
      state: index % 4 === 0 ? "failed" : index % 3 === 0 ? "running" : index % 5 === 4 ? "none" : "passed",
      total: index % 4 === 4 ? 0 : 12,
      passed: index % 4 === 0 ? 10 : 12,
      failed: index % 4 === 0 ? 2 : 0,
      running: index % 3 === 0 ? 4 : 0,
    },
    headBranch: `feature/part-${index + 1}`,
    labels: index % 3 === 0 ? [BACKEND] : [],
  };
}
