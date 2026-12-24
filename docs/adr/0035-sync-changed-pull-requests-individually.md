# 0035 - Sync: fetch each changed pull request on its own and remember what was stored

- **Status:** Accepted
- **Date:** 2026-12-24
- **Issues:** [#480](https://github.com/cerinoligutom/PRism/issues/480), [#481](https://github.com/cerinoligutom/PRism/issues/481), [#482](https://github.com/cerinoligutom/PRism/issues/482), [#483](https://github.com/cerinoligutom/PRism/issues/483), [#484](https://github.com/cerinoligutom/PRism/issues/484), [#485](https://github.com/cerinoligutom/PRism/issues/485), [#486](https://github.com/cerinoligutom/PRism/issues/486), [#487](https://github.com/cerinoligutom/PRism/issues/487), [#488](https://github.com/cerinoligutom/PRism/issues/488), [#490](https://github.com/cerinoligutom/PRism/issues/490), [#491](https://github.com/cerinoligutom/PRism/issues/491), [#492](https://github.com/cerinoligutom/PRism/issues/492), [#494](https://github.com/cerinoligutom/PRism/issues/494), [#495](https://github.com/cerinoligutom/PRism/issues/495), [#496](https://github.com/cerinoligutom/PRism/issues/496), [#497](https://github.com/cerinoligutom/PRism/issues/497), [#498](https://github.com/cerinoligutom/PRism/issues/498)
- **Deciders:** @cerinoligutom

## Context

ADR 0004 and ADR 0009 describe a sync that searches for the pull requests that concern an account, skips the ones that haven't changed and fetches the rest. Nearly all of the issues above are about things it hid or lost. Most of those come from how it chose what to fetch:

- "Has this changed?" was answered from saved responses: ETags, hashes of GraphQL answers and page results. They were saved before the data was, so a failure in between made the next sync skip something that had never been stored.
- An error on one pull request ended the sync, and every pull request after it waited until that one worked again.
- The searches only return open pull requests. One that was merged or closed dropped out of them, and nothing looked it up to find out why.
- The list to fetch came from the repositories stored for an account. Accounts that share a repository had one row between them, so only one of them synced it.
- A scan looked for mentions in comments dated after the previous scan, and missed the ones posted while a sync was running.
- Some changes don't move a pull request's `updatedAt`, so they never counted as a change.

Two more come from how it told what's new to the user. Marking something as seen stored the current time, which also covered what no sync had brought yet. And a review request was new if the reviewer hadn't been in the list before, so nobody noticed when they reviewed and were asked again between two syncs.

On public repositories, `updatedAt` turned out to cover nearly everything. Across 2,355 pull requests it was as new as the latest event of every kind PRism shows, apart from three where it was up to nine seconds older. Checks had finished after it on 349 of 1,901. Resolving a review thread doesn't move it either: of 4,349 threads compared twice, the one that was resolved without any other activity left it as it was.

## Decision drivers

- Whatever fails, the next sync that works puts it right.
- One pull request can't hold up the others, and one account can't change what another sees.
- A quiet sync has to stay cheap, because most syncs find nothing new. The budget from ADR 0004 still applies: under 20% of 5,000 requests an hour.
- What the user has read or archived survives, even if the searches leave the pull request out for a while.

## Considered options

1. **Remember per account which version of each pull request was stored.** Fetch the ones whose `updatedAt` is newer, one at a time, and ask for the little that `updatedAt` misses in batches.
2. **Keep the saved responses, and save them after the data.** Fixes the lost changes only. GraphQL has no conditional requests, so an unchanged answer costs as much as a new one and the hash saves no more than a few writes.
3. **Fetch everything in every sync.** Always right, and needs no bookkeeping. It takes at least two requests per pull request, so 200 of them would use almost half of the hourly budget at the default interval.

## Decision

We will go with **Option 1**.

### One sync of one account

1. **Search.** All three searches run before anything is stored, and one transaction stores what they found. The relation flags are what the searches say now, so a flag turns off when its search stops matching. If a search reached its limit of 200 results, the pull requests that only another search returned keep its flag.
2. **Fetch what changed.** `pull_request_viewer_relations.detail_updated_at` is the `updatedAt` of the version that was last stored completely for this account, and NULL means none. The sync fetches every pull request the account has a relation to whose stored `updatedAt` is newer, and every open one that the searches stopped returning. The ones that failed last time come after all the others.
3. **Refresh the rest.** One query asks for the check results, merge status and resolved threads of 25 pull requests at a time.
4. **Sweep.** Archive and delete what's over.

The marker is written last, after the detail, the timeline and the notifications. A failure anywhere before that means the pull request is fetched again. GitHub's timestamps are whole seconds, so a pull request that changed in the second its fetch began counts as out of date.

### When something fails

- A pull request that fails is reported in the activity panel and the sync goes on. After five failures in a row it stops fetching, because the next one would most likely fail too, and goes on with the refresh. The ones that failed go last in the next sync, so a few that always fail can't keep it from the rest.
- The sync as a whole only counts as failed if it gave up and nothing is up to date.
- Being signed out or rate limited stops the sync at once.
- One pull request that GitHub can't answer for fails its whole refresh, so a refresh that fails is asked for again in halves. What still fails is counted in the summary, and the next sync tries again.
- After GitHub limits an account, PRism waits as long as GitHub says and at least a minute. If GitHub doesn't say, it waits for the next regular sync, which in Manual mode is when the user refreshes.
- The dashboard and the badge update whenever the searches were stored, even if the sync ends early.
- Removing an account stops the sync that's running for it. It used to carry on and fail, and the status bar kept showing that ([#498](https://github.com/cerinoligutom/PRism/issues/498)).

### Pull requests that the searches stop returning

| What GitHub says | What PRism does |
|---|---|
| Merged or closed | Stores that and keeps the relation, so auto-archive and the 60-day clean-up apply |
| Still open | Stores that and marks the relation as gone. The pull request stopped involving the account, or the searches missed it |
| Not readable | Marks the relation as gone |
| Nothing, the request failed | Keeps everything and asks again in the next sync |

A relation that's gone (`gone_at`) is in none of the open views, doesn't need attention and doesn't notify. It stays for 60 days, because it holds what the user has read and archived, and pull requests do come back. A review is requested again, or access returns. Or a pull request slipped from one page of results to another while a sync read them, which takes no more than someone pushing to it. Once the searches return it, everything's as it was. One that the user archived stays in Archive meanwhile.

After the 60 days the relation is deleted. A pull request that no account has a relation to goes with it.

### Accounts that share a repository

- Each account syncs the pull requests it has a relation to, whichever account's row the repository is in.
- A repository is recognised by GitHub's id, now in `repos.github_id`. `repos.id` is a local id, and accounts that share a repository have a row each.
- One that was deleted and created again under the same name is another repository, so it isn't tracked until the user says so. The older row keeps its pull requests and its Tracked setting, under a placeholder name until GitHub returns it under a new one. So does the row of a renamed repository whose name another one took over.
- Removing an account hands the pull requests it shared to the account that's left, which gets a row for the repository if it has none yet.
- Tracked goes by which accounts track the repository, whichever account's row its pull requests are in. It compares GitHub's ids, because a new name reaches the accounts one sync at a time.
- An open conversation shows a thread as unread if any of the accounts it concerns hasn't seen it, and marking it as seen counts for all of them. A notification opens the pull request as the account it was for.

### What needs attention, and what's deleted

- Only open pull requests need attention or notify. A comment that arrives together with a merge does neither, because bots often comment on a merge. The filter chips and sidebar dots only count open ones too.
- A conversation that's already in the inbox stays unread until it's seen, even if the pull request is merged or closed in the meantime. A review request or requested changes don't, because there's nothing left to do about them.
- A review request or requested changes only notify if the user hasn't opened the pull request since they came in. That's the rule ADR 0033 set for the dot. So a second review that requests changes notifies again, and one that was dealt with doesn't.
- PRism deletes a pull request 60 days after it was merged or closed and every account archived it. It has done that since [#218](https://github.com/cerinoligutom/PRism/pull/218), but no ADR said so, and it deleted open ones as well. Those now stay. With auto-archive off nothing archives the ones that the user leaves, so those go 60 days after they ended.
- A pull request that's reopened comes out of the archive, unless it was archived by hand while it was open.
- Deleting a pull request marks its notifications as read, because there's nothing left in PRism to open.

### What the user has seen

What the user has seen goes up to the newest comment or review that PRism had when they looked. Nobody has seen what was posted after the last sync ([#494](https://github.com/cerinoligutom/PRism/issues/494)).

- Marking a thread, the comments or the reviews as seen stores the time of the newest one, instead of the current time.
- Opening a pull request settles the requested changes that PRism had, and `changes_requested_seen_at` stores the time of the newest. ADR 0033 compared them with the time of opening, so ones that were submitted before it and synced after it never lit the dot. A review request still goes by the time of opening, because its own time is when PRism first saw it.
- A review comment that the user wrote says that they had read the thread up to when they wrote it. It doesn't count from when they submitted the review, because a reply can come in while they're still writing.

The list of requested reviewers doesn't say since when somebody has been in it, so a request counts from the first sync that finds them there. Whoever reviews and is asked again between two syncs never leaves the list. So a `review_requested` event that's newer than the last stored one for the same person makes it a new request ([#495](https://github.com/cerinoligutom/PRism/issues/495)). `payload.subject` says who was asked. Events that were stored before the upgrade don't have it, so the first sync after it can't tell.

### Mentions

- Each comment and review stores the logins it mentions, written together with the text. There's no scan and no watermark, so there's no moment at which one can be missed.
- An account matches its own login, so accounts that share a pull request each get their own mentions.
- The logins come from the HTML that GitHub returns for each comment, which links every mention. In the Markdown, `@alice` can also be code, or the start of `@alice/tools` ([#496](https://github.com/cerinoligutom/PRism/issues/496)). In 2,527 public comments a search of the Markdown found 1,311 logins, of which GitHub linked 1,050, and GitHub linked none that it missed. ADR 0015 accepted the extra ones, because telling them apart took a Markdown parser.
- Nobody else sees the comments of a review before it's submitted, so they count from then (`publishedAt`) and not from when they were written.

### Reviews and timelines

- PRism stores the newest 100 reviews of a pull request. It used to store the oldest 30, but GitHub counts every reply in a thread as a review. Of 329 open public pull requests with more than five comments, 64 had more than 30.
- A reviewer's state is their latest approval or request for changes until that's dismissed, as on GitHub. A comment only counts for a reviewer without one.
- PRism reads the first page of a timeline and the newest four, with 100 events each. It used to read the oldest five, so past 500 events it never saw a new one ([#497](https://github.com/cerinoligutom/PRism/issues/497)). What's in between is missing from the Timeline tab.

## Consequences

### Positive

- A failure costs time and nothing else. The next sync that works picks up where it left off.
- Merged and closed pull requests are recorded, leave Tracked, and reach Archive, with the exception below.
- Check results, merge conflicts and resolved threads show after the next sync.
- A quiet sync of 50 pull requests takes five requests. The most the searches can return takes 36, which is under 9% of the hourly budget at the default interval.

### Negative

- Every sync asks again for things that mostly haven't changed. GitHub takes two to five seconds to answer for 25 pull requests.
- Accounts that share a pull request each fetch it.
- After this upgrade every pull request is fetched once more, because all markers start as NULL. A mention that was missed before can light up then, and a conversation that's still unread can notify once more.
- `updatedAt` has to cover everything outside the refresh. If GitHub adds an event that doesn't move it, the refresh has to ask for that too.
- Only the first 100 threads of a pull request are refreshed. The others follow when it changes. Reviews older than the newest 100 aren't stored.
- Nothing asks about a relation that's gone. If its pull request is merged or closed meanwhile, PRism doesn't notice. It never reaches Archive, and goes with the relation. That takes a search that missed it in the last sync before it ended, or access that was lost at the time.
- A pull request past the 200 results of a search that no other search returns counts as gone too. It leaves the views until something happens on it, which moves it to the top of the results.
- Taking a pull request that's gone out of Archive hides it, until it involves the account again or the 60 days are over.

### Neutral / follow-ups

- The `etags` table is only used for the list of repositories in Settings now.
- PRism now asks for `fullDatabaseId`, because GitHub is removing `databaseId` from pull requests and review comments. It's the same number.
- Between closing and archiving, a pull request is in none of the views. That's 30 days by default (ADR 0018).
- The per-check detail in ADR 0030 hasn't been built. When it is, the refresh has to write it too.
- ADR [0036](0036-list-tracked-repositories-with-graphql.md) adds the open pull requests of tracked repositories, which ADR 0009 describes and nothing listed so far.

## References

- Supersedes in part ADR [0004](0004-sync-polling-with-etag.md) (conditional requests), ADR [0009](0009-pull-request-discovery-via-search-api.md) (pruning, and the cap of 100 pull requests per sync, which was never built), ADR [0015](0015-triage-state-model.md) and ADR [0032](0032-prune-pre-0031-notification-remnants.md) (the mention scan), and ADR [0031](0031-conversation-unit-attention-and-rearm-dispatch.md) (the mention flag, notifications of deleted pull requests, and when a review request or requested changes notify again).
- Changes details in ADR [0006](0006-graphql-first-rest-fallback.md), ADR [0007](0007-status-timeline-from-timeline-events-api.md) and ADR [0029](0029-sync-owns-conversation-persistence.md), which relied on saved responses, in ADR [0027](0027-timeline-event-expansion.md) (the subject of a review request), and in ADR [0033](0033-single-attention-dot-and-action-scoped-clearing.md) (what counts as seen).
- Migrations: `0029_repo_github_id.sql`, `0030_pull_request_sync_state.sql`, `0031_deleted_pull_request_notifications.sql`, `0032_comment_mentions.sql`, `0033_changes_requested_seen.sql`.
- GitHub docs: [rate limits for the GraphQL API](https://docs.github.com/en/graphql/overview/rate-limits-and-query-limits-for-the-graphql-api), [best practices for the REST API](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api).
