export type OsName = "macos" | "windows" | "linux";

export function detectOs(
  platform: string = typeof navigator === "undefined" ? "" : navigator.platform,
  userAgent: string = typeof navigator === "undefined" ? "" : navigator.userAgent,
): OsName {
  const haystack = `${platform} ${userAgent}`.toLowerCase();
  if (haystack.includes("mac") || haystack.includes("iphone") || haystack.includes("ipad")) {
    return "macos";
  }
  if (haystack.includes("win")) return "windows";
  return "linux";
}

/** Keys as people read them: "Mod+R" is "\u2318R" on the Mac and "Ctrl+R" elsewhere. */
export function keyLabel(keys: string, os: OsName = detectOs()): string {
  return keys.replace("Mod+", os === "macos" ? "\u2318" : "Ctrl+");
}

export function osDisplayName(os: string): string {
  switch (os) {
    case "macos":
      return "macOS";
    case "windows":
      return "Windows";
    case "linux":
      return "Linux";
    default:
      return os;
  }
}

export function keychainName(os: OsName): string {
  switch (os) {
    case "macos":
      return "the macOS keychain";
    case "windows":
      return "Windows Credential Manager";
    case "linux":
      return "your desktop's keyring";
  }
}

export function notificationOptionText(os: OsName): string {
  const base = "For everything that gets a dot, while you're not looking at PRism.";
  switch (os) {
    case "macos":
      return `${base} If none arrive, allow PRism in System Settings, under Notifications.`;
    case "windows":
      return `${base} If none arrive, allow PRism in the Windows settings, under System and Notifications.`;
    case "linux":
      return `${base} If none arrive, allow PRism in the settings of your desktop.`;
  }
}
