# 0036 - Tracked: list the open pull requests of tracked repositories with GraphQL

- **Status:** Accepted
- **Date:** 2026-12-24
- **Issue:** [#489](https://github.com/cerinoligutom/PRism/issues/489)
- **Deciders:** @cerinoligutom

## Context

ADR 0009 describes Tracked as the open pull requests in the repositories the user picked, whether they involve the user or not. The searches only return pull requests that involve the account, and the step that was to list the others was never built. So Tracked showed nothing that wasn't in the other views already.

ADR 0009 planned one REST request per repository, and a view that doesn't use the relations table. The sync has changed since (ADR 0035), and that table now holds what each account has read and archived.

## Decision drivers

- Pull requests that involve the user come first. Tracking a busy repository can't hold them up for long or use up the hourly budget.
- Reading and archiving work in Tracked as they do in the other views.
- A repository that can't be read doesn't hold up the others, and nothing disappears because a request failed.
- Nobody gets a notification about a pull request that doesn't involve them.

## Considered options

1. **GraphQL, several repositories per request.** One request can ask for a page of each.
2. **REST `/repos/{owner}/{name}/pulls`, as ADR 0009 planned.** Takes a request per repository in every sync. With ETags a quiet one would be free, but then PRism has to rely on saved responses again, and ADR 0035 removed those because they lost changes.
3. **Search with `repo:` qualifiers.** Searches leave a pull request out now and then (ADR 0035), and a repository that the account can't read looks the same as one without open pull requests.

What option 1 costs, measured on public repositories:

| Repositories per request | Pull requests | Time | Points |
|---|---|---|---|
| 1 | 50 | 1.4 to 1.6 s | 1 |
| 5 | 250 | 2.0 s | 1 |
| 10 | 500 | 3.1 to 3.4 s | 1 |
| 20 | 1,000 | 5.5 s | 1 |

GitHub ends a request after ten seconds.

## Decision

We will go with **Option 1**, ten repositories at a time.

### One sync of one account

After the pull requests that involve the account (ADR 0035), a sync does three things for the repositories it tracks:

1. **List.** Ask for their open pull requests, the most recently updated first, up to 200 per repository. If that takes more than one page, the first page is read again at the end, because a pull request that's updated in the meantime moves there.
2. **Store.** Give the account a relation to each pull request on the list. A relation without any flags means that the account only tracks the repository.
3. **Fetch and refresh.** Do for these what ADR 0035 describes, for at most 100 each. The next sync goes on with the rest.

The dashboard updates before the listing, after it, and at the end. A row that hasn't been fetched yet says so, and so does its conversation.

Tracking a repository starts a sync. Untracking it takes its pull requests out of Tracked at once, and the next sync deletes the ones that don't involve the account, archived or not.

### When a pull request leaves the list

| What happened | What PRism does |
|---|---|
| It was merged or closed, or 200 others were updated after it | Deletes the relation, and with the last one the pull request |
| The same, but the user had archived it | Looks it up once and keeps it, so Archive shows it as merged or closed. The 60 days of ADR 0035 apply |
| It stopped involving the account | Keeps it in Tracked, with what the user has read |
| Its repository couldn't be listed, or GitHub left something out of the list | Keeps everything, and asks again in the next sync |

ADR 0035 keeps a relation for 60 days after the pull request stopped involving the account. One without flags goes at once. A busy repository merges dozens of pull requests a day, PRism stores the whole conversation of each, and all that's lost is whether the user had read it.

### When something fails

- A request that fails is repeated for one repository at a time, so one that GitHub can't answer for doesn't take nine others along. After five failures in a row the sync stops listing and goes on with what it has.
- A repository that's gone, or that the account can't read, is reported in the activity panel and never ends the listing. The panel holds 200 entries and a long sync has more, so its last one says how many repositories couldn't be listed.
- The sync as a whole only counts as failed if nothing is up to date, as in ADR 0035.

### Attention

There's no rule that keeps a tracked pull request quiet. It takes a mention, a reply or a review request to light one up, and a pull request with any of those involves the account.

### Accounts that share a pull request

- Each account that tracks a repository lists it, and has its own archive.
- Opening a pull request marks it as read for every account with a relation to it. A relation that's added later starts out read as well.
- A thread is unread until every account that it concerns has seen it. An account that only tracks the repository counts if there are no others.
- A link opens the pull request as an account that it involves, if there is one.

## Consequences

### Positive

- Tracked shows the open pull requests of a repository, and so can answer "what's going on there".
- A quiet sync takes one more request for every ten tracked repositories, and up to four for the refresh.

### Negative

- It takes several syncs until every pull request of a busy repository has been fetched. A sync that fetches 100 runs for a few minutes and uses 100 of the 5,000 GraphQL requests per hour, and as many REST requests. At the default interval that's about 15% of each until it has caught up.
- In a repository with more than 200 open pull requests, the others are missing. GitHub's order isn't exact either: of 1,163 pull requests in six repositories, six had been updated after ones that came before them.
- Only the 100 that were updated last are refreshed. The checks of an older one are as they were when it last changed.
- A pull request that stops involving the account is missing from Tracked until the list brings it back. That's a matter of seconds, unless the repository can't be listed.
- Accounts that track the same repository each fetch its pull requests.
- If five repositories in a row fail in every sync, the ones after them are never listed.

### Neutral / follow-ups

- Lists can have thousands of rows now. The slowest dashboard query takes 9 ms with 1,000 tracked pull requests and 34 ms with 4,000. A row takes 2 ms to render, so a list of more than 100 only renders the rows near its visible part. "Open all" asks before it opens more than 15 tabs.
- A sync can take minutes, so filtering and archiving no longer wait for it to end.
- Untracking a busy repository deletes hundreds of pull requests in one go. For each of them SQLite read all of `timeline_events` and `pull_request_viewer_relations`, which blocked the database for a second or more. Both have an index for it now, and deleting 1,000 takes about 10 ms.
- A repository that's renamed on GitHub stays tracked, because GitHub answers to the old name as well. If another repository takes that name, PRism can't find the renamed one any more. The activity panel says so in every sync, until the list in Settings -> Repositories brings the new name (ADR 0035).

## References

- Supersedes in part ADR [0009](0009-pull-request-discovery-via-search-api.md): the REST listing, and that Tracked doesn't use the relations table.
- Builds on ADR [0035](0035-sync-changed-pull-requests-individually.md).
- GitHub docs: [timeouts](https://docs.github.com/en/graphql/overview/rate-limits-and-query-limits-for-the-graphql-api#timeouts).
