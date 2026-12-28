export interface KeyboardShortcut {
  readonly keys: readonly string[];
  readonly label: string;
}

/** Every key PRism listens for, in the order the keyboard dialog lists them. */
export const KEYBOARD_SHORTCUTS: readonly KeyboardShortcut[] = [
  { keys: ["j", "\u2193"], label: "Next pull request" },
  { keys: ["k", "\u2191"], label: "Previous pull request" },
  { keys: ["Enter"], label: "Open the pull request" },
  { keys: ["o", "Mod+click"], label: "Open on GitHub" },
  { keys: ["Shift+O"], label: "Open all in the group on GitHub" },
  { keys: ["d"], label: "Mark the conversation as done" },
  { keys: ["e"], label: "Archive or take out of the archive" },
  { keys: ["Mod+Z"], label: "Undo" },
  { keys: ["/", "Mod+K"], label: "Search or filter" },
  { keys: ["Mod+,"], label: "Open settings" },
  { keys: ["Esc"], label: "Leave the search or close the pull request" },
  { keys: ["Mod+R", "F5"], label: "Sync now" },
  { keys: ["?"], label: "Show this dialog" },
];
