export interface PullRequestLink {
  readonly owner: string;
  readonly repo: string;
  readonly number: number;
}

function decodePart(part: string): string | null {
  try {
    return decodeURIComponent(part);
  } catch {
    return null;
  }
}

/**
 * Reads a github.com pull request address. Query strings, hashes and
 * sub-pages such as /files all point at the same pull request.
 */
export function parsePullRequestUrl(href: string): PullRequestLink | null {
  let url: URL;
  try {
    url = new URL(href);
  } catch {
    return null;
  }
  if (url.protocol !== "https:" || url.hostname.toLowerCase() !== "github.com") {
    return null;
  }
  const match = /^\/([^/]+)\/([^/]+)\/pull\/(\d+)(?:\/.*)?$/.exec(url.pathname);
  if (match === null) return null;
  const owner = decodePart(match[1] ?? "");
  const repo = decodePart(match[2] ?? "");
  const number = Number(match[3]);
  if (owner === null || repo === null) return null;
  if (owner.length === 0 || repo.length === 0) return null;
  if (!Number.isSafeInteger(number) || number <= 0) return null;
  return { owner, repo, number };
}

/** The same pull request on Unravel, whose addresses have the shape of GitHub's. */
export function unravelUrl(pullRequest: {
  readonly owner: string;
  readonly repo: string;
  readonly number: number;
}): string {
  return `https://www.unravel.sh/${pullRequest.owner}/${pullRequest.repo}/pull/${pullRequest.number}`;
}
