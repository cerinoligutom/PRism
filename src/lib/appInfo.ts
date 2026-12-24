import type { AppInfo } from "@/api/types";
import { osDisplayName } from "@/lib/platform";

export function builtDateText(builtAt: string): string | null {
  if (builtAt === "" || builtAt === "unknown") return null;
  const date = new Date(builtAt);
  if (Number.isNaN(date.getTime())) return null;
  return new Intl.DateTimeFormat("en-AU", {
    day: "numeric",
    month: "long",
    year: "numeric",
    timeZone: "UTC",
  }).format(date);
}

export function appInfoLine(info: AppInfo): string {
  const date = builtDateText(info.built_at);
  const built = date === null ? "an unknown date" : date;
  return `Built from ${info.commit} on ${built}, for ${osDisplayName(info.os)} on ${info.arch}`;
}

/** One line with version, commit, date, system and architecture. */
export function appInfoCopyLine(info: AppInfo): string {
  const date = builtDateText(info.built_at);
  const built = date ?? info.built_at;
  return `PRism ${info.version}, commit ${info.commit}, built ${built}, ${osDisplayName(info.os)} ${info.arch}`;
}
