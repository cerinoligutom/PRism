import type { Component } from "vue";
import { CircleAlert, Clock, CloudOff, EyeOff, ShieldAlert, WifiOff } from "@lucide/vue";

import type { SyncProblem } from "@/api/types";

export type SyncProblemKind = SyncProblem | "unreadable";
export type SyncProblemTone = "info" | "warning" | "danger";

export interface SyncProblemEntry {
  readonly icon: Component;
  readonly tone: SyncProblemTone;
  /** The few words the sync line shows. Null when it isn't a failed sync. */
  readonly word: string | null;
}

export const SYNC_PROBLEMS = {
  offline: { icon: WifiOff, tone: "warning", word: "Offline" },
  outage: { icon: CloudOff, tone: "warning", word: "GitHub has a problem" },
  rate_limited: { icon: Clock, tone: "warning", word: "Limited by GitHub" },
  signed_out: { icon: ShieldAlert, tone: "danger", word: "Signed out" },
  keychain: { icon: ShieldAlert, tone: "danger", word: "Can't read the sign-in" },
  unexpected: { icon: CircleAlert, tone: "danger", word: "Sync failed" },
  unreadable: { icon: EyeOff, tone: "info", word: null },
} as const satisfies Record<SyncProblemKind, SyncProblemEntry>;
