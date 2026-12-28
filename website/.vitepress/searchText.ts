import { GUIDE_PANE_STATS, plainGuideText } from "../../src/lib/guide";
import { standingText } from "../../src/lib/signals";

import {
  GUIDE_FIGURE_ALT,
  askSigns,
  checkSigns,
  colourSigns,
  keyListLabels,
  paneStatsData,
  reviewerExtraSigns,
  reviewerSigns,
  rowParts,
  sectionSigns,
  standingSigns,
  stateSigns,
  threadSigns,
  workStatSigns,
  type AskBoxId,
  type SectionSignGroup,
} from "./theme/docs/data";

/** Keeps a text from an app string from turning into Markdown syntax. */
function escapeMarkdown(text: string): string {
  return text.replace(/[\\`*_[\]<>]/g, "\\$&");
}

function sentence(short: string, text: string): string {
  return escapeMarkdown(`${plainGuideText(short)} ${plainGuideText(text)}`);
}

function attribute(source: string, name: string): string | null {
  const match = new RegExp(`\\b${name}\\s*=\\s*(?:"([^"]*)"|'([^']*)'|([^\\s/>]+))`).exec(source);
  if (match === null) return null;
  return match[1] ?? match[2] ?? match[3] ?? null;
}

function askBoxId(value: string | null): AskBoxId {
  return value === "review" || value === "way" || value === "good" ? value : "reply";
}

function sectionGroup(value: string | null): SectionSignGroup {
  return value === "others" ? "others" : "you";
}

const COMPONENT_TEXTS: Readonly<Record<string, (attributes: string) => string>> = {
  RowParts: () =>
    [
      escapeMarkdown(GUIDE_FIGURE_ALT),
      ...rowParts().map((part) =>
        sentence(`${part.number} ${part.name}`, part.text),
      ),
    ].join(" "),
  AskSigns: (attributes) => {
    const box = askSigns(askBoxId(attribute(attributes, "group")));
    return [
      ...box.rows.map((row) => sentence(row.short, row.text)),
      escapeMarkdown(box.foot),
    ].join(" ");
  },
  StateSigns: () =>
    stateSigns()
      .map((row) => sentence(row.short, row.text))
      .join(" "),
  StandingSigns: () =>
    standingSigns()
      .map((row) =>
        escapeMarkdown(
          `${row.standing.word} ${standingText(row.standing)} ${plainGuideText(row.text)}`,
        ),
      )
      .join(" "),
  ThreadSigns: () =>
    threadSigns()
      .map((row) => sentence(row.short, row.text))
      .join(" "),
  ReviewerSigns: () =>
    [
      ...reviewerSigns().map((row) => sentence(row.short, row.text)),
      ...reviewerExtraSigns().map((row) => sentence(row.short, row.text)),
    ].join(" "),
  CheckSigns: () =>
    checkSigns()
      .map((row) => sentence(row.short, row.text))
      .join(" "),
  ColourSigns: () =>
    colourSigns()
      .map((row) => sentence(row.name, row.text))
      .join(" "),
  SectionSigns: (attributes) =>
    sectionSigns(sectionGroup(attribute(attributes, "group")))
      .map((row) => sentence(row.name, row.explanation))
      .join(" "),
  PaneStats: () =>
    paneStatsData()
      .stats.map((stat) => sentence(stat.label, GUIDE_PANE_STATS[stat.id]))
      .join(" "),
  WorkStats: () =>
    workStatSigns()
      .map((row) => sentence(row.label, row.text))
      .join(" "),
  KeyList: () =>
    keyListLabels()
      .map((row) => {
        const keys = row.keys
          .map((key) => (key.differs ? `${key.mac} or ${key.other}` : key.mac))
          .join(" ");
        return `${escapeMarkdown(row.label)}: ${escapeMarkdown(keys)}`;
      })
      .join(" "),
};

const TAG_PATTERN = /<(\/?)([A-Z][A-Za-z0-9]*)((?:[^<>"']|"[^"]*"|'[^']*')*)>/g;

/** Words people search for that the text doesn't use: `<!-- also: shortcuts, hotkeys -->`. */
const MORE_WORDS_PATTERN = /<!-- also: (.+?) -->/g;

/** The Markdown of a page as the search reads it: with the words its components show, and more. */
export function searchText(markdown: string): string {
  return markdown
    .replace(MORE_WORDS_PATTERN, "$1")
    .replace(TAG_PATTERN, (whole: string, slash: string, rawName: string, rest: string) => {
      const build = COMPONENT_TEXTS[rawName];
      if (build === undefined) return whole;
      if (slash === "/") return "";
      return build(rest);
    });
}
