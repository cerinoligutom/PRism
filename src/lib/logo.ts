/**
 * The logo on a grid of 64 by 64. Light enters a prism and leaves it in four
 * colours. The rays all come from the point where the light enters, and end
 * level with the tip and the foot of the prism.
 *
 * `PRismLogo` draws it in the window. Run `pnpm artwork` after a change here:
 * it redraws the app icons, the installers and the logo files in `docs/design/`.
 */
export const LOGO = {
  lineWidth: 4.4,
  prism: "M29 13L49 49H9Z",
  light: { x1: 3, y1: 32, x2: 17.5, y2: 32 },
  /** Their colours are the same in every theme, as on the app icon. */
  rays: [
    { x1: 36, y1: 24, x2: 60, y2: 13, stroke: "#ff6f69" },
    { x1: 38.6, y1: 28.6, x2: 60, y2: 25, stroke: "#e9ab2b" },
    { x1: 42, y1: 34.8, x2: 60, y2: 37, stroke: "#61c568" },
    { x1: 46.6, y1: 43.5, x2: 60, y2: 49, stroke: "#cb86db" },
  ],
} as const;
