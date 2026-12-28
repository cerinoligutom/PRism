import { UNRELEASED_VERSION } from "@/lib/changelogSections";
import { compareVersions } from "@/lib/semver";
import type { ChangeVersion } from "../../data/changes.data";

export interface ShownVersion {
  readonly version: string;
  readonly heading: string;
  readonly date: string;
  readonly dateLabel: string;
  /** Empty for a version that's out. */
  readonly note: string;
  readonly html: string;
}

/**
 * What the page lists, newest first: the versions people can have. CHANGELOG.md
 * is ahead of that, because a version is in it before its release is out. While
 * the newest release is a pre-release, it has the oldest part that isn't out yet.
 */
export function shownVersions(
  versions: readonly ChangeVersion[],
  newest: { readonly version: string; readonly prerelease: boolean },
): ShownVersion[] {
  const isOut = ({ version }: ChangeVersion): boolean =>
    version !== UNRELEASED_VERSION && compareVersions(version, newest.version) <= 0;
  const out = versions
    .filter(isOut)
    .map((entry) => ({ ...entry, heading: entry.version, note: "" }));
  const coming = versions.filter((entry) => !isOut(entry)).at(-1);
  if (!newest.prerelease || coming === undefined) return out;

  const [number = ""] = newest.version.split("-");
  const soFar: ShownVersion = {
    ...coming,
    heading: `${number}, so far`,
    date: "",
    dateLabel: "",
    note: `${number} isn't finished yet, but you can try the pre-release ${newest.version}.`,
  };
  return [soFar, ...out];
}
