import type { Repository } from "@/api/types";

export const MAX_OTHER_REPOSITORIES = 100;

export interface RepoSlug {
  readonly owner: string;
  readonly name: string;
  readonly slug: string;
}

export interface RepositoryView {
  readonly tracked: readonly Repository[];
  readonly others: readonly Repository[];
  readonly hiddenOthers: number;
  readonly trackedTotal: number;
  readonly othersTotal: number;
  readonly candidate: RepoSlug | null;
}

function repoText(repo: Pick<Repository, "owner" | "name">): string {
  return `${repo.owner}/${repo.name}`;
}

function compareRepositories(a: Repository, b: Repository): number {
  const left = repoText(a).toLowerCase();
  const right = repoText(b).toLowerCase();
  if (left < right) return -1;
  if (left > right) return 1;
  return 0;
}

export function parseRepoSlug(input: string): RepoSlug | null {
  const trimmed = input.trim();
  const match = /^([A-Za-z0-9._-]+)\/([A-Za-z0-9._-]+)$/.exec(trimmed);
  if (match === null) return null;
  const owner = match[1] ?? "";
  const name = match[2] ?? "";
  if (owner.length === 0 || name.length === 0) return null;
  return { owner, name, slug: `${owner}/${name}` };
}

export function searchRepositories(
  repositories: readonly Repository[],
  query: string,
): Repository[] {
  const needle = query.trim().toLowerCase();
  if (needle.length === 0) return repositories.slice();
  return repositories.filter((repo) => repoText(repo).toLowerCase().includes(needle));
}

/** The names of the tracked ones, for the groups of `repositoryView`. */
export function trackedNames(repositories: readonly Repository[]): ReadonlySet<string> {
  return new Set(
    repositories.filter((repo) => repo.is_tracked).map((repo) => repoText(repo).toLowerCase()),
  );
}

export function repositoryView(
  repositories: readonly Repository[],
  query: string,
  underTracked: ReadonlySet<string> = trackedNames(repositories),
): RepositoryView {
  const isUnderTracked = (repo: Repository): boolean =>
    underTracked.has(repoText(repo).toLowerCase());
  const matched = searchRepositories(repositories, query);
  const tracked = matched.filter(isUnderTracked).sort(compareRepositories);
  const others = matched.filter((repo) => !isUnderTracked(repo)).sort(compareRepositories);
  const shownOthers = others.slice(0, MAX_OTHER_REPOSITORIES);
  const slug = parseRepoSlug(query);
  const known =
    slug === null
      ? false
      : repositories.some(
          (repo) => repoText(repo).toLowerCase() === slug.slug.toLowerCase(),
        );
  return {
    tracked,
    others: shownOthers,
    hiddenOthers: Math.max(0, others.length - shownOthers.length),
    trackedTotal: tracked.length,
    othersTotal: others.length,
    candidate: slug !== null && !known ? slug : null,
  };
}

/** What the empty box says: no repositories yet, or nothing matched the search. */
export function emptyRepositoriesText(query: string): string {
  if (query.trim().length === 0) {
    return "No repositories yet. Type owner/name to track one.";
  }
  return "Nothing matches. Type owner/name to track a repository that isn't in the list.";
}
