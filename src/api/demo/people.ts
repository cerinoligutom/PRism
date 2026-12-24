import type { Person, Reviewer, ReviewerState } from "../types";
import { initials } from "@/lib/format";

const AVATAR_COLOURS: Record<string, string> = {
  ada: "#2a9d8f",
  "ben-okafor": "#f4a261",
  chi: "#7b61ff",
  "dana-k": "#e85d75",
  emeka: "#06d6a0",
  "farah-h": "#4cc9f0",
  you: "#c77dff",
  renovate: "#6c757d",
  coderabbit: "#6c757d",
};

const PALETTE = [
  "#2a9d8f",
  "#f4a261",
  "#7b61ff",
  "#e85d75",
  "#06d6a0",
  "#4cc9f0",
  "#c77dff",
  "#6c757d",
];

function colourFor(login: string): string {
  const known = AVATAR_COLOURS[login];
  if (known !== undefined) return known;
  let hash = 0;
  for (let index = 0; index < login.length; index += 1) {
    hash = (hash * 31 + login.charCodeAt(index)) | 0;
  }
  const slot = Math.abs(hash) % PALETTE.length;
  return PALETTE[slot] ?? "#6c757d";
}

const avatarCache = new Map<string, string>();

function avatarPicture(login: string): string {
  const cached = avatarCache.get(login);
  if (cached !== undefined) return cached;
  const label = initials(login);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><rect width="40" height="40" fill="${colourFor(login)}"/><text x="20" y="26" text-anchor="middle" font-family="sans-serif" font-size="15" font-weight="600" fill="#fff">${label}</text></svg>`;
  const url = `data:image/svg+xml,${encodeURIComponent(svg)}`;
  avatarCache.set(login, url);
  return url;
}

const people = new Map<string, Person>();

export function person(login: string, isBot = false): Person {
  const key = `${login}:${isBot ? "bot" : "person"}`;
  const cached = people.get(key);
  if (cached !== undefined) return cached;
  const made: Person = {
    login,
    avatar_url: avatarPicture(login),
    is_bot: isBot,
  };
  people.set(key, made);
  return made;
}

export function bot(login: string): Person {
  return person(login, true);
}

export function reviewerOf(login: string): Reviewer {
  if (login === "team") return teamReviewer();
  const known = person(login);
  return {
    kind: known.is_bot ? "bot" : "person",
    name: known.login,
    avatar_url: known.avatar_url,
  };
}

export function teamReviewer(name = "acme/platform"): Reviewer {
  return { kind: "team", name, avatar_url: null };
}

export function reviewerState(
  reviewer: Reviewer,
  progress: ReviewerState["progress"],
  at: number | null,
  isYou = false,
): ReviewerState {
  return { reviewer, is_you: isYou, progress, at };
}

export type PersonKey =
  | "ada"
  | "ben"
  | "chi"
  | "dana"
  | "emeka"
  | "farah"
  | "you"
  | "renovate"
  | "coderabbit";

export const PEOPLE: Record<PersonKey, Person> = {
  ada: person("ada"),
  ben: person("ben-okafor"),
  chi: person("chi"),
  dana: person("dana-k"),
  emeka: person("emeka"),
  farah: person("farah-h"),
  you: person("you"),
  renovate: bot("renovate"),
  coderabbit: bot("coderabbit"),
};

export const TEAM_ACME: Reviewer = teamReviewer("acme/platform");
