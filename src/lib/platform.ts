import type { AtLogin } from "@/api/types";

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
      return `${base} If none arrive, or the icon in the Dock never shows a number, allow PRism in System Settings, under Notifications.`;
    case "windows":
      return `${base} If none arrive, allow PRism in the Windows settings, under System and Notifications.`;
    case "linux":
      return `${base} If none arrive, allow PRism in the settings of your desktop.`;
  }
}

export function trayIconOptionName(os: OsName): string {
  switch (os) {
    case "macos":
      return "Icon in the menu bar";
    case "windows":
      return "Icon next to the clock";
    case "linux":
      return "Icon in the top bar or panel";
  }
}

export function trayIconOptionText(os: OsName): string {
  const base = "Says how many pull requests have something new, and lists them";
  switch (os) {
    case "macos":
      return base;
    case "windows":
      return `${base}. Without it, PRism quits when you close its window.`;
    case "linux":
      return `${base}. Without it, PRism quits when you close its window. GNOME only shows it with an extension such as AppIndicator.`;
  }
}

export function trayRowsOptionLabels(os: OsName): readonly [string, string] {
  return os === "macos" ? ["One line", "Two lines"] : ["Short", "Full"];
}

export function trayRowsOptionText(os: OsName, fullRows: boolean): string {
  if (os === "macos") {
    return fullRows
      ? "The title, and who wants what below it"
      : "The title, and a few words at the end";
  }
  return fullRows
    ? "The title, and who wants what behind it"
    : "The title, and a few words behind it";
}

export function trayRowEndOptionText(os: OsName, fullRows: boolean): string {
  if (fullRows) {
    return os === "macos"
      ? "With two lines, it's in the second one"
      : "Full rows say it already";
  }
  return os === "macos"
    ? "Point at a row to see who wants what"
    : "Choose full rows to see who wants what";
}

export function atLoginOptionText(
  os: OsName,
  state: AtLogin,
  trayIcon: boolean,
): string {
  if (state === "blocked") {
    return "macOS doesn't allow it yet. Turn on PRism in System Settings, under General and Login Items.";
  }
  if (os !== "macos" && !trayIcon) {
    return "With its window, because its icon is turned off";
  }
  return "In the background, without its window";
}
