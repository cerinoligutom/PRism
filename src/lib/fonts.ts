const WEIGHTS = [400, 500, 600, 700];

/** Loads PRism's own font. The system's font stands in for it until then. */
export async function loadFonts(): Promise<void> {
  await Promise.all(WEIGHTS.map((weight) => document.fonts.load(`${weight} 13px "Mona Sans"`)));
}
