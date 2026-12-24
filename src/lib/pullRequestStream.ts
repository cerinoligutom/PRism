import type { StreamEntry } from "@/api/types";

export interface StreamEntryRow {
  readonly kind: "entry";
  readonly key: string;
  readonly entry: StreamEntry;
}

export interface StreamGroupRow {
  readonly kind: "bot-group";
  readonly key: string;
  readonly entries: readonly StreamEntry[];
  readonly at: number;
  readonly label: string;
}

export type StreamRow = StreamEntryRow | StreamGroupRow;

export function isBotEntry(entry: StreamEntry): boolean {
  return entry.comment.author?.is_bot === true;
}

function uniqueAuthors(entries: readonly StreamEntry[]): string[] {
  const names: string[] = [];
  for (const entry of entries) {
    const login = entry.comment.author?.login ?? "";
    if (login !== "" && !names.includes(login)) names.push(login);
  }
  return names;
}

export function botGroupLabel(count: number, names: readonly string[]): string {
  let who = "bots";
  if (names.length === 1) who = names[0] ?? who;
  else if (names.length === 2) who = `${names[0]} and ${names[1]}`;
  else if (names.length > 2) who = `${names[0]}, ${names[1]} and ${names.length - 2} more`;
  const noun = count === 1 ? "comment" : "comments";
  return `${count} ${noun} by ${who}`;
}

/**
 * Consecutive bot entries fold into one line. A comment that is new to the
 * reader stays visible on its own and breaks the run around it.
 */
export function groupStreamEntries(
  stream: readonly StreamEntry[],
  newCommentIds: ReadonlySet<string>,
): readonly StreamRow[] {
  const rows: StreamRow[] = [];
  let run: StreamEntry[] = [];

  const flush = (): void => {
    const first = run[0];
    if (first === undefined) return;
    if (run.length === 1) {
      rows.push({ kind: "entry", key: first.comment.id, entry: first });
    } else {
      rows.push({
        kind: "bot-group",
        key: `bots-${first.comment.id}`,
        entries: [...run],
        at: Math.max(...run.map((entry) => entry.comment.at)),
        label: botGroupLabel(run.length, uniqueAuthors(run)),
      });
    }
    run = [];
  };

  for (const entry of stream) {
    if (isBotEntry(entry) && !newCommentIds.has(entry.comment.id)) {
      run.push(entry);
    } else {
      flush();
      rows.push({ kind: "entry", key: entry.comment.id, entry });
    }
  }
  flush();
  return rows;
}
