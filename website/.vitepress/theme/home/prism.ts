import { LOGO } from "@/lib/logo";

const RAYS = [
  { colour: "var(--danger)", out: 21.5, end: 46, phoneEnd: 14 },
  { colour: "var(--warning-mark)", out: 26.7, end: 122, phoneEnd: 58 },
  { colour: "var(--success)", out: 32, end: 198, phoneEnd: 106 },
  { colour: "var(--info)", out: 37.3, end: 274, phoneEnd: 154 },
  { colour: "var(--accent)", out: 42.8, end: 350, phoneEnd: 200 },
] as const;

/** From which line on the left to which ray on the right a spark runs, one after the other. */
export const RUNS = [
  { line: 1, ray: 0 },
  { line: 5, ray: 3 },
  { line: 10, ray: 1 },
  { line: 4, ray: 4 },
  { line: 7, ray: 2 },
] as const;

export interface PrismRay {
  readonly colour: string;
  readonly line: string;
  readonly faint: string;
}

export interface PrismRun {
  readonly colour: string;
  readonly path: string;
}

export interface PrismDrawing {
  readonly viewBox: string;
  readonly wires: readonly string[];
  readonly beam: string;
  readonly beamWidth: number;
  readonly rays: readonly PrismRay[];
  readonly runs: readonly PrismRun[];
  readonly prism: string;
  readonly prismWidth: number;
  /** Where the light enters the prism and gets its colour. */
  readonly entry: number;
}

/** Puts LOGO.prism's 64 by 64 grid on this drawing's grid, so the shape has one source. */
function placePrism(px: (x: number) => number, py: (y: number) => number): string {
  const commands = LOGO.prism.match(/[MLHVZ][^MLHVZ]*/gi) ?? [];
  return commands
    .map((part) => {
      const command = part[0] ?? "";
      const numbers = part
        .slice(1)
        .trim()
        .split(/[\s,]+/)
        .filter(Boolean)
        .map(Number);
      const placed: number[] = [];
      if (command.toUpperCase() === "H") {
        for (const value of numbers) placed.push(px(value));
      } else if (command.toUpperCase() === "V") {
        for (const value of numbers) placed.push(py(value));
      } else {
        for (let i = 0; i + 1 < numbers.length; i += 2) {
          const x = numbers[i];
          const y = numbers[i + 1];
          if (x === undefined || y === undefined) continue;
          placed.push(px(x), py(y));
        }
      }
      return `${command}${placed.join(" ")}`;
    })
    .join(" ");
}

function edge(y: number): number {
  return 29 + ((y - 13) * 20) / 36;
}

function buildWide(): PrismDrawing {
  const k = 5.2;
  const ox = 171;
  const oy = 198 - 32 * k;
  const px = (x: number) => ox + x * k;
  const py = (y: number) => oy + y * k;
  const entry = px(18.6);
  const wires = Array.from({ length: 11 }, (_, i) => {
    const y = 18 + 36 * i;
    return `M0 ${y} C 70 ${y}, 82 198, 176 198`;
  });
  const rays = RAYS.map((ray) => {
    const y = ray.out;
    const yy = py(y);
    return {
      colour: ray.colour,
      line: `M${px(edge(y)) + 5} ${yy} L602 ${ray.end}`,
      faint: `M${entry} 198 L${px(edge(y) - 0.6)} ${yy}`,
    };
  });
  const runs = RUNS.map(({ line, ray }) => {
    const { colour, out, end } = RAYS[ray];
    return {
      colour,
      path: `${wires[line]} H${entry} L${px(edge(out))} ${py(out)} L602 ${end}`,
    };
  });
  return {
    viewBox: "0 0 600 396",
    wires,
    beam: `M158 198 H${px(18.1) - 1}`,
    beamWidth: 5,
    rays,
    runs,
    prism: placePrism(px, py),
    prismWidth: 5.2,
    entry,
  };
}

function buildPhone(): PrismDrawing {
  const k = 3.6;
  const ox = 52;
  const oy = -4;
  const px = (x: number) => ox + x * k;
  const py = (y: number) => oy + y * k;
  const wires = Array.from({ length: 9 }, (_, i) => {
    const y = 20 + 22 * i;
    return `M-30 ${y} C 20 ${y}, 20 ${py(32)}, 78 ${py(32)}`;
  });
  const rays = RAYS.map((ray) => {
    const y = ray.out;
    return {
      colour: ray.colour,
      line: `M${px(edge(y)) + 4} ${py(y)} L420 ${ray.phoneEnd * 1.05 - 6}`,
      faint: "",
    };
  });
  return {
    viewBox: "0 0 340 240",
    wires,
    beam: `M70 ${py(32)} H${px(18.1) - 1}`,
    beamWidth: 4,
    rays,
    runs: [],
    prism: placePrism(px, py),
    prismWidth: 4.2,
    entry: px(18.6),
  };
}

export const WIDE_PRISM = buildWide();
export const PHONE_PRISM = buildPhone();
