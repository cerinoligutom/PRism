# 0035 - Sync: fetch each changed pull request on its own and remember what was stored

- **Status:** Accepted
- **Date:** 2026-12-24
- **Issues:** [#480](https://github.com/cerinoligutom/PRism/issues/480), [#481](https://github.com/cerinoligutom/PRism/issues/481), [#482](https://github.com/cerinoligutom/PRism/issues/482), [#483](https://github.com/cerinoligutom/PRism/issues/483), [#484](https://github.com/cerinoligutom/PRism/issues/484), [#485](https://github.com/cerinoligutom/PRism/issues/485), [#486](https://github.com/cerinoligutom/PRism/issues/486), [#487](https://github.com/cerinoligutom/PRism/issues/487), [#488](https://github.com/cerinoligutom/PRism/issues/488), [#490](https://github.com/cerinoligutom/PRism/issues/490)
- **Deciders:** @cerinoligutom

## Context

ADR 0004 and ADR 0009 describe a sync that searches for the pull requests that concern an account, skips the ones that haven't changed and fetches the rest. The ten issues above are about things it hid or lost. Most of them come from how it chose what to fetch:

- "Has this changed?" was answered from saved responses: ETags, hashes of GraphQL answers and page results. They were saved before the data was, so a failure in between made the next sync skip something that had never been stored.
- An error on one pull request ended the sync, and every pull request after it waited until that one worked again.
- The searches only return open pull requests. One that was merged or closed dropped out of them, and nothing looked it up to find out why.
- The list to fetch came from the repositories stored for an account. Accounts that share a repository had one row between them, so only one of them synced it.
- A scan looked for mentions in comments dated after the previous scan, and missed the ones posted while a sync was running.
- Some changes don't move a pull request's `updatedAt`, so they never counted as a change.

On public repositories, `updatedAt` turned out to cover nearly everything. Across 2,355 pull requests it was as new as the latest event of every kind PRism shows, apart from three where it was up to nine seconds older. Checks had finished after it on 349 of 1,901. Resolving a review thread doesn't move it either: of 4,349 threads compared twice, the one that was resolved without any other activity left it as it was.

## Decision drivers

- Whatever fails, the next sync that works puts it right.
- One pull request can't hold up the others, and one account can't change what another sees.
- A quiet sync has to stay cheap, because most syncs find nothing new. The budget from ADR 0004 still applies: under 20% of 5,000 requests an hour.
- What the user has read or archived survives, for as long as the pull request does.

## Considered options

1. **Remember per account which version of each pull request was stored.** Fetch the ones whose `updatedAt` is newer, one at a time, and ask for the little that `updatedAt` misses in batches.
2. **Keep the saved responses, and save them after the data.** Fixes the lost changes only. GraphQL has no conditional requests, so an unchanged answer costs as much as a new one and the hash saves no more than a few writes.
3. **Fetch everything in every sync.** Always right, and needs no bookkeeping. It takes at least two requests per pull request, so 200 of them would use almost half of the hourly budget at the default interval.

## Decision

We will go with **Option 1**.

### One sync of one account

1. **Search.** All three searches run before anything is stored, and one transaction stores what they found. The relation flags are what the searches say now, so a flag turns off when its search stops matching. A search that reached its limit of 200 results leaves the flag of the pull requests it didn't return alone.
2. **Fetch what changed.** `pull_request_viewer_relations.detail_updated_at` is the `updatedAt` of the version that was last stored completely for this account, and NULL means none. The sync fetches every pull request the account has a relation to whose stored `updatedAt` is newer, and every open one that the searches stopped returning.
3. **Refresh the rest.** One query asks for the check results, merge status and resolved threads of 25 pull requests at a time.
4. **Sweep.** Archive and delete what's over.

The marker is written last, after the detail, the timeline and the notifications. A failure anywhere before that means the pull request is fetched again. GitHub's timestamps are whole seconds, so a pull request that changed in the second its fetch began counts as out of date.

### When something fails

- A pull request that fails is reported in the activity panel and the sync goes on. After five failures in a row it stops, because the next one would most likely fail too.
- Being signed out or rate limited stops the sync at once.
- A failed refresh is counted in the summary, and the next sync tries again.
- After GitHub limits an account, PRism waits at least a minute, as GitHub asks.
- The dashboard and the badge update whenever the searches were stored, even if the sync ends early.

### Pull requests that the searches stop returning

| What GitHub says | What PRism does |
|---|---|
| Merged or closed | Stores that and keeps the relation, so auto-archive and the 60-day clean-up apply |
| Still open | Drops this account's relation. The pull request stopped involving it, or is past the searches' limit |
| Not readable | Drops this account's relation |
| Nothing, the request failed | Keeps everything and asks again in the next sync |

A pull request that no account has a relation to is deleted at the end of a completed sync.

### Accounts that share a repository

- Each account syncs the pull requests it has a relation to, whichever account's row the repository is in.
- A repository is recognised by GitHub's id, now in `repos.github_id`. `repos.id` is a local id, and accounts that share a repository have a row each.
- Removing an account hands the pull requests it shared to the account that's left.

### What needs attention, and what's deleted

- Only open pull requests need attention or notify. A comment that arrives together with a merge does neither, because bots often comment on a merge. The filter chips and sidebar dots only count open ones too.
- A conversation that's already in the inbox stays unread until it's seen, even if the pull request is merged or closed in the meantime. A review request or requested changes don't, because there's nothing left to do about them.
- PRism deletes a pull request 60 days after it was merged or closed and every account archived it. It has done that since [#218](https://github.com/cerinoligutom/PRism/pull/218), but no ADR said so, and it deleted open ones as well. Those now stay.
- A pull request that's reopened comes out of the archive, unless it was archived by hand while it was open.
- Deleting a pull request marks its notifications as read, because there's nothing left in PRism to open.

### Mentions

- Each comment and review stores the logins it mentions, written together with the text. There's no scan and no watermark, so there's no moment at which one can be missed.
- An account matches its own login, so accounts that share a pull request each get their own mentions.

## Consequences

### Positive

- A failure costs time and nothing else. The next sync that works picks up where it left off.
- Merged and closed pull requests are recorded, leave Tracked, and reach Archive.
- Check results, merge conflicts and resolved threads show after the next sync.
- A quiet sync of 50 pull requests takes five requests. The most the searches can return takes 36, which is under 9% of the hourly budget at the default interval.

### Negative

- Every sync asks again for things that mostly haven't changed. GitHub takes two to five seconds to answer for 25 pull requests.
- Accounts that share a pull request each fetch it.
- After this upgrade every pull request is fetched once more, because all markers start as NULL. A mention that was missed before can light up then.
- `updatedAt` has to cover everything outside the refresh. If GitHub adds an event that doesn't move it, the refresh has to ask for that too.
- Only the first 100 threads of a pull request are refreshed. The others follow when it changes.

### Neutral / follow-ups

- The `etags` table is only used for the list of repositories in Settings now.
- Between closing and archiving, a pull request is in none of the views. That's 30 days by default (ADR 0018).
- The per-check detail in ADR 0030 hasn't been built. When it is, the refresh has to write it too.
- [#489](https://github.com/cerinoligutom/PRism/issues/489) lists the open pull requests of tracked repositories, which ADR 0009 describes and nothing does yet.

## References

- Supersedes in part ADR [0004](0004-sync-polling-with-etag.md) (conditional requests), ADR [0009](0009-pull-request-discovery-via-search-api.md) (pruning, and the cap of 100 pull requests per sync, which was never built), ADR [0015](0015-triage-state-model.md) and ADR [0032](0032-prune-pre-0031-notification-remnants.md) (the mention scan), and ADR [0031](0031-conversation-unit-attention-and-rearm-dispatch.md) (the mention flag, and notifications of deleted pull requests).
- Changes details in ADR [0006](0006-graphql-first-rest-fallback.md), ADR [0007](0007-status-timeline-from-timeline-events-api.md) and ADR [0029](0029-sync-owns-conversation-persistence.md), which relied on saved responses.
- Migrations: `0029_repo_github_id.sql`, `0030_pull_request_detail_marker.sql`, `0031_deleted_pull_request_notifications.sql`, `0032_comment_mentions.sql`.
- GitHub docs: [rate limits for the GraphQL API](https://docs.github.com/en/graphql/overview/rate-limits-and-query-limits-for-the-graphql-api), [best practices for the REST API](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api).
