export interface TitlePart {
  readonly text: string;
  readonly code: boolean;
}

function backtickRunLength(input: string, start: number): number {
  let length = 0;
  while (input[start + length] === "`") length += 1;
  return length;
}

function findClosingRun(input: string, from: number, length: number): number {
  let index = from;
  while (index < input.length) {
    if (input[index] !== "`") {
      index += 1;
      continue;
    }
    const run = backtickRunLength(input, index);
    if (run === length) return index;
    index += run;
  }
  return -1;
}

function trimCodeSpace(text: string): string {
  if (!text.startsWith(" ") || !text.endsWith(" ") || text.trim() === "") return text;
  return text.slice(1, -1);
}

/** Splits a title into text and Markdown code spans. */
export function titleParts(title: string): readonly TitlePart[] {
  const parts: TitlePart[] = [];
  let plain = "";
  let index = 0;
  while (index < title.length) {
    if (title[index] !== "`") {
      plain += title[index] ?? "";
      index += 1;
      continue;
    }
    const run = backtickRunLength(title, index);
    const close = findClosingRun(title, index + run, run);
    if (close === -1) {
      plain += title.slice(index, index + run);
      index += run;
      continue;
    }
    if (plain !== "") {
      parts.push({ text: plain, code: false });
      plain = "";
    }
    parts.push({
      text: trimCodeSpace(title.slice(index + run, close)),
      code: true,
    });
    index = close + run;
  }
  if (plain !== "") parts.push({ text: plain, code: false });
  return parts;
}

export function plainTitle(title: string): string {
  return titleParts(title)
    .map((part) => part.text)
    .join("");
}
