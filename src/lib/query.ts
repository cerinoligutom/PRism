import type { Row, Sort } from "@/api/types";
import { nowSeconds } from "./format";
import { plainTitle } from "./title";

const STALE_SECONDS = 7 * 24 * 60 * 60;

type SearchKey = "author" | "repo" | "label" | "reviewer" | "is";

const IS_VALUES: ReadonlySet<string> = new Set([
  "new",
  "draft",
  "approved",
  "changes",
  "queued",
  "failing",
  "running",
  "conflicts",
  "unresolved",
  "unassigned",
  "stale",
]);

interface RawToken {
  readonly raw: string;
  readonly start: number;
  readonly end: number;
}

type Token =
  | { readonly kind: "plain"; readonly value: string; readonly negated: boolean }
  | {
      readonly kind: SearchKey;
      readonly value: string;
      readonly quoted: boolean;
      readonly negated: boolean;
    };

function scanTokens(input: string): RawToken[] {
  const tokens: RawToken[] = [];
  let index = 0;
  while (index < input.length) {
    while (index < input.length && /\s/.test(input[index] ?? "")) index += 1;
    if (index >= input.length) break;
    const start = index;
    let quoted = false;
    while (index < input.length) {
      const char = input[index] ?? "";
      if (char === '"') {
        quoted = !quoted;
        index += 1;
        continue;
      }
      if (!quoted && /\s/.test(char)) break;
      index += 1;
    }
    tokens.push({ raw: input.slice(start, index), start, end: index });
  }
  return tokens;
}

function isQuoted(value: string): boolean {
  return value.length >= 2 && value.startsWith('"') && value.endsWith('"');
}

function unquote(value: string): string {
  const trimmed = value.trim();
  return isQuoted(trimmed) ? trimmed.slice(1, -1) : trimmed.replace(/"/g, "");
}

function normalise(value: string): string {
  return value
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase();
}

/** `is:fai` filters nothing yet, otherwise the list goes blank on the way to `is:failing`. */
function isUnfinished(key: SearchKey, value: string): boolean {
  if (value.length === 0) return true;
  if (key !== "is") return false;
  const typed = value.toLowerCase();
  return !IS_VALUES.has(typed) && [...IS_VALUES].some((known) => known.startsWith(typed));
}

/** Null for a filter that's still being typed. */
function parseToken(rawToken: string): Token | null {
  let body = rawToken;
  let negated = false;
  if (body.startsWith("-") && body.length > 1) {
    negated = true;
    body = body.slice(1);
  }
  const colon = body.indexOf(":");
  if (colon > 0) {
    const key = body.slice(0, colon).toLowerCase();
    const rawValue = body.slice(colon + 1);
    const value = unquote(rawValue);
    const searchKey = asSearchKey(key);
    if (searchKey !== null) {
      if (isUnfinished(searchKey, value)) return null;
      if (searchKey === "is" && !IS_VALUES.has(value.toLowerCase())) {
        return { kind: "plain", value: unquote(body), negated };
      }
      return { kind: searchKey, value, quoted: isQuoted(rawValue), negated };
    }
  }
  return { kind: "plain", value: unquote(body), negated };
}

function asSearchKey(key: string): SearchKey | null {
  switch (key) {
    case "author":
    case "repo":
    case "label":
    case "reviewer":
    case "is":
      return key;
    default:
      return null;
  }
}

function rowFields(row: Row): string[] {
  const repository = `${row.owner}/${row.repo}`;
  return [
    normalise(plainTitle(row.title)),
    normalise(repository),
    normalise(row.author?.login ?? ""),
    normalise(row.head_branch),
    normalise(`#${row.number}`),
  ];
}

function matchesPlain(fields: readonly string[], value: string): boolean {
  const needle = normalise(value).replace(/`/g, "");
  if (needle.length === 0) return true;
  return fields.some((field) => field.includes(needle));
}

/** A part of the name is enough. In quotes it has to be the whole name. */
function matchesName(name: string, value: string, quoted: boolean): boolean {
  const needle = normalise(value);
  return quoted ? normalise(name) === needle : normalise(name).includes(needle);
}

function matchesIs(row: Row, value: string, now: number): boolean {
  switch (value.toLowerCase()) {
    case "new":
      return row.is_new;
    case "draft":
      return row.status === "draft";
    case "approved":
      return row.status === "approved";
    case "changes":
      return row.status === "changes_requested";
    case "queued":
      return row.status === "queued" || row.queue !== null;
    case "failing":
      return row.checks.state === "failed" || row.checks.failed > 0;
    case "running":
      return row.checks.state === "running" || row.checks.running > 0;
    case "conflicts":
      return row.has_conflicts;
    case "unresolved":
      return row.threads.needs_you + row.threads.open > 0;
    case "unassigned":
      return row.reviewers.length === 0;
    case "stale":
      return now - row.updated_at >= STALE_SECONDS;
    default:
      return false;
  }
}

/** The names a filter can mean. A repository goes by `web` and by `acme/web`. */
function namesFor(row: Row, key: Exclude<SearchKey, "is">): string[] {
  switch (key) {
    case "author":
      return row.author === null ? [] : [row.author.login];
    case "repo":
      return [row.repo, `${row.owner}/${row.repo}`];
    case "label":
      return row.labels.map((label) => label.name);
    case "reviewer":
      return row.reviewers.map((state) => state.reviewer.name);
  }
}

function matchesToken(row: Row, token: Token, fields: readonly string[], now: number): boolean {
  if (token.kind === "plain") return matchesPlain(fields, token.value);
  if (token.kind === "is") return matchesIs(row, token.value, now);
  return namesFor(row, token.kind).some((name) => matchesName(name, token.value, token.quoted));
}

/** Parse the search field into a predicate over rows. */
export function parseQuery(text: string, now: number = nowSeconds()): (row: Row) => boolean {
  const tokens: Token[] = [];
  for (const raw of scanTokens(text)) {
    const token = parseToken(raw.raw);
    if (token !== null) tokens.push(token);
  }
  return (row: Row) => {
    if (tokens.length === 0) return true;
    const fields = rowFields(row);
    for (const token of tokens) {
      const hit = matchesToken(row, token, fields, now);
      if (token.negated ? hit : !hit) return false;
    }
    return true;
  };
}

/** Sort value guard used by saved views and route queries. */
export function isSort(value: string): value is Sort {
  return value === "updated" || value === "newest" || value === "oldest" || value === "longest";
}

function canonicalToken(raw: string): string {
  return raw.trim().toLowerCase();
}

export function hasToken(text: string, token: string): boolean {
  const target = canonicalToken(token);
  return scanTokens(text).some((item) => canonicalToken(item.raw) === target);
}

export function addToken(text: string, token: string): string {
  if (hasToken(text, token)) return text.trim();
  const trimmed = text.trim();
  return trimmed.length === 0 ? token : `${trimmed} ${token}`;
}

export function removeToken(text: string, token: string): string {
  const target = canonicalToken(token);
  const spans = scanTokens(text).filter((item) => canonicalToken(item.raw) === target);
  if (spans.length === 0) return text.trim();
  let result = "";
  let cursor = 0;
  for (const span of spans) {
    result += text.slice(cursor, span.start);
    cursor = span.end;
  }
  result += text.slice(cursor);
  return result.replace(/\s+/g, " ").trim();
}

export function toggleToken(text: string, token: string): string {
  return hasToken(text, token) ? removeToken(text, token) : addToken(text, token);
}
