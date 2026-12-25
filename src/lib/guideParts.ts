import { GUIDE_PART_ORDER, type GuidePartId } from "./guide";

export interface GuidePartRect {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

export type GuidePartBoxes = Partial<Record<GuidePartId, GuidePartRect>>;

export interface GuideNumber {
  readonly id: GuidePartId;
  readonly left: number;
  readonly top: number;
}

export interface GuideLine {
  readonly id: GuidePartId;
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

export interface GuideOutline extends GuidePartRect {
  readonly id: GuidePartId;
}

export interface GuidePartLayout {
  readonly numbers: readonly GuideNumber[];
  readonly lines: readonly GuideLine[];
  readonly outlines: readonly GuideOutline[];
}

export const GUIDE_NUMBER_SIZE = 18;
const NUMBER_TOP = 4;
const LINE_TOP = NUMBER_TOP + GUIDE_NUMBER_SIZE + 2;
const MIN_NUMBER_GAP = 20;
const OUTLINE_PAD = 3;
const LEFT_EDGE_NUMBER = 0;
const LEFT_LINE_START = GUIDE_NUMBER_SIZE + 2;
const ASK_MIDDLE = 12;
const ABOUT_LINE_LENGTH = 18;
const ABOUT_GAP = 4;

function topPartIds(compact: boolean): readonly GuidePartId[] {
  if (compact) return GUIDE_PART_ORDER.filter((id) => id !== "asks");
  return ["new", "state", "title", "threads", "reviewers", "checks"];
}

function desiredCenter(id: GuidePartId, box: GuidePartRect): number {
  const cap = id === "title" ? 120 : 60;
  return box.left + Math.min(box.width / 2, cap);
}

function placeTopNumbers(
  boxes: GuidePartBoxes,
  compact: boolean,
  numbers: Map<GuidePartId, GuideNumber>,
  lines: Map<GuidePartId, GuideLine>,
): void {
  const order = GUIDE_PART_ORDER;
  const candidates = topPartIds(compact)
    .flatMap((id) => {
      const box = boxes[id];
      return box === undefined ? [] : [{ id, box, center: desiredCenter(id, box) }];
    })
    .sort(
      (a, b) =>
        a.center - b.center || order.indexOf(a.id) - order.indexOf(b.id),
    );
  let previous: number | null = null;
  for (const candidate of candidates) {
    const center: number =
      previous === null
        ? candidate.center
        : Math.max(candidate.center, previous + MIN_NUMBER_GAP);
    previous = center;
    numbers.set(candidate.id, {
      id: candidate.id,
      left: center - GUIDE_NUMBER_SIZE / 2,
      top: NUMBER_TOP,
    });
    lines.set(candidate.id, {
      id: candidate.id,
      left: center - 0.5,
      top: LINE_TOP,
      width: 1,
      height: Math.max(0, candidate.box.top - 2 - LINE_TOP),
    });
  }
}

function placeLeftEdge(
  boxes: GuidePartBoxes,
  numbers: Map<GuidePartId, GuideNumber>,
  lines: Map<GuidePartId, GuideLine>,
): void {
  const at = (id: "standing" | "asks", centerY: number): void => {
    const box = boxes[id];
    if (box === undefined) return;
    numbers.set(id, {
      id,
      left: LEFT_EDGE_NUMBER,
      top: centerY - GUIDE_NUMBER_SIZE / 2,
    });
    lines.set(id, {
      id,
      left: LEFT_LINE_START,
      top: centerY - 0.5,
      width: Math.max(0, box.left - LEFT_LINE_START - 4),
      height: 1,
    });
  };
  const standing = boxes.standing;
  if (standing !== undefined) at("standing", standing.top + standing.height / 2);
  const asks = boxes.asks;
  if (asks !== undefined) at("asks", asks.top + ASK_MIDDLE);
}

function placeAbout(
  boxes: GuidePartBoxes,
  numbers: Map<GuidePartId, GuideNumber>,
  lines: Map<GuidePartId, GuideLine>,
): void {
  const about = boxes.about;
  if (about === undefined) return;
  const right = about.left + about.width;
  const centerY = about.top + about.height / 2;
  // A narrow row has little room before the threads, so the line gets shorter there.
  const room = boxes.threads === undefined ? Infinity : boxes.threads.left - right;
  const length = Math.min(ABOUT_LINE_LENGTH, room - GUIDE_NUMBER_SIZE - 3 * ABOUT_GAP);
  if (length > 0) {
    lines.set("about", {
      id: "about",
      left: right + ABOUT_GAP,
      top: centerY - 0.5,
      width: length,
      height: 1,
    });
  }
  numbers.set("about", {
    id: "about",
    left: right + (length > 0 ? length + 2 * ABOUT_GAP : ABOUT_GAP),
    top: centerY - GUIDE_NUMBER_SIZE / 2,
  });
}

function outlinesFor(boxes: GuidePartBoxes): readonly GuideOutline[] {
  const result: GuideOutline[] = [];
  for (const id of GUIDE_PART_ORDER) {
    const box = boxes[id];
    if (box === undefined) continue;
    result.push({
      id,
      left: box.left - OUTLINE_PAD,
      top: box.top - OUTLINE_PAD,
      width: box.width + OUTLINE_PAD * 2,
      height: box.height + OUTLINE_PAD * 2,
    });
  }
  return result;
}

/** Where the numbers and their lines go, from the boxes of the row's parts. */
export function guidePartLayout(
  boxes: GuidePartBoxes,
  compact: boolean,
): GuidePartLayout {
  const numberMap = new Map<GuidePartId, GuideNumber>();
  const lineMap = new Map<GuidePartId, GuideLine>();
  placeTopNumbers(boxes, compact, numberMap, lineMap);
  if (!compact) {
    placeLeftEdge(boxes, numberMap, lineMap);
    placeAbout(boxes, numberMap, lineMap);
  } else {
    const asks = boxes.asks;
    if (asks !== undefined) {
      placeLeftEdge({ asks }, numberMap, lineMap);
    }
  }
  return {
    numbers: GUIDE_PART_ORDER.flatMap((id) => {
      const number = numberMap.get(id);
      return number === undefined ? [] : [number];
    }),
    lines: GUIDE_PART_ORDER.flatMap((id) => {
      const line = lineMap.get(id);
      return line === undefined ? [] : [line];
    }),
    outlines: outlinesFor(boxes),
  };
}
