// `navigator.platform` is deprecated but is the only API Tauri's embedded
// webview reports consistently across macOS, Windows, and Linux.
export type ModifierGlyph = "\u2318" | "Ctrl";

export function usePlatformModifier(): ModifierGlyph {
  return /Mac|iPhone|iPad/.test(navigator.platform) ? "\u2318" : "Ctrl";
}
