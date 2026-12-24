import type { ChangelogEntry } from "./changelog";

export interface WhatsNewLaunchInput {
  readonly accountsLoaded: boolean;
  readonly settingsLoaded: boolean;
  readonly hasAccount: boolean;
  readonly currentVersion: string;
  readonly lastSeen: string | null;
  readonly entries: readonly ChangelogEntry[];
}

export type WhatsNewLaunch =
  | { readonly kind: "wait" }
  | { readonly kind: "save"; readonly version: string }
  | {
      readonly kind: "show";
      readonly version: string;
      readonly entries: readonly ChangelogEntry[];
    };

/** Decide whether the launch "What's new" dialog opens, is skipped, or waits. */
export function whatsNewLaunch(input: WhatsNewLaunchInput): WhatsNewLaunch {
  if (!input.accountsLoaded || !input.settingsLoaded || !input.hasAccount) {
    return { kind: "wait" };
  }
  if (input.lastSeen === null) {
    return { kind: "save", version: input.currentVersion };
  }
  if (input.entries.length === 0) {
    return { kind: "save", version: input.currentVersion };
  }
  return {
    kind: "show",
    version: input.currentVersion,
    entries: input.entries,
  };
}
