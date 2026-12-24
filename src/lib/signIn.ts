import { keychainName, type OsName } from "@/lib/platform";

export const WELCOME_TITLE = "See where you're needed";
export const WELCOME_TEXT =
  "PRism collects every pull request that involves you on GitHub, and says what each one asks of you.";
export const CODE_TITLE = "Enter this code on GitHub";
export const CODE_TEXT = "GitHub asks for it, then for your approval.";
/** Both in one, where a dialog has its own title. */
export const CODE_LEAD = "Enter this code on GitHub, then approve PRism there.";
export const COPIED_TEXT = "The code is copied. Paste it on the page that opened.";
export const COPY_FAILED_TEXT = "Type this code on the page that opened.";

export function readOnlyText(os: OsName): string {
  return `PRism only reads. Replying, reviewing and merging stay on GitHub. Your sign-in is kept in ${keychainName(os)}.`;
}

/** Split a device code into the groups shown in the code boxes. */
export function codeGroups(code: string): string[] {
  const trimmed = code.trim();
  const parts = trimmed.split(/[^A-Za-z0-9]+/).filter((part) => part.length > 0);
  if (parts.length > 1) return parts;
  if (trimmed.length <= 4) return trimmed.length === 0 ? [] : [trimmed];
  const compact = trimmed.replace(/[^A-Za-z0-9]/g, "");
  const groups: string[] = [];
  for (let index = 0; index < compact.length; index += 4) {
    groups.push(compact.slice(index, index + 4));
  }
  return groups;
}
