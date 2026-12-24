/** The same pull request on Unravel, whose addresses have the shape of GitHub's. */
export function unravelUrl(pullRequest: {
  readonly owner: string;
  readonly repo: string;
  readonly number: number;
}): string {
  return `https://www.unravel.sh/${pullRequest.owner}/${pullRequest.repo}/pull/${pullRequest.number}`;
}
