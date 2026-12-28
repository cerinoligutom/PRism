/** What 1rem is at the default text size. */
const DEFAULT_REM = 16;

/** A length in pixels of the default text size, for a style that's set in code. It grows with the text size. */
export function rem(pixels: number): string {
  return `${pixels / DEFAULT_REM}rem`;
}

/** How much larger than the default everything is: 1, 1.125 or 1.25 in the app, and what the browser is set to on the website. A measured length divided by it is in pixels of the default size. */
export function textScale(): number {
  if (typeof document === "undefined") return 1;
  const size = Number.parseFloat(getComputedStyle(document.documentElement).fontSize);
  return Number.isFinite(size) && size > 0 ? size / DEFAULT_REM : 1;
}
