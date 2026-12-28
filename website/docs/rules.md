---
description: The exact rules for sections, labels and conversations, and where they differ from GitHub.
---

# How PRism decides

You don't need this page to use PRism. It has the exact rules, for when you wonder why a pull request is where it is.

## Whose it is {#yours}
<!-- also: Dependabot, Renovate -->

A pull request is yours when you wrote it, or when a bot wrote it and you're assigned to it. If you were asked to review the bot's work, it counts as someone else's until you have.

## Its section {#sections}

Each pull request is in the first section that fits. For one of yours:

| Section | When |
| --- | --- |
| Merging | It's in the merge queue. |
| Needs action | Changes were requested, a check failed, it has conflicts, you haven't submitted your own review on it, or a branch rule is all that's left in the way. For drafts, none of that counts. |
| Needs your reply | Someone waits for your answer in a conversation. |
| Your drafts | It's a draft. |
| Ready to merge | It's approved, or needs no approval and nobody was asked. Its checks passed, and it has no conflicts. |
| Waiting for review or checks | Everything else. |

For someone else's:

| Section | When |
| --- | --- |
| Needs your review | You were asked to review, or you started a review and haven't submitted it. |
| Needs your reply | Someone waits for your answer in a conversation. |
| Needs your teams' review | One of your teams was asked to review. |

Anything else someone else wrote isn't in the inbox.

Within a section, the pull request that asked something of you last comes first. Where nothing is asked of you, such as in **Your drafts**, it's the one updated last.

## Different from GitHub {#github}

These are GitHub's own sections, with **Needs your reply** added. PRism differs in five places:

- **Ready to merge** means that you can merge it now. GitHub also lists approved ones with checks running, or with a branch rule in the way.
- **After you ask for another look** at requested changes, it's the reviewer's turn. So the pull request moves from **Needs action** to **Waiting for review or checks**.
- **Where you can't merge,** an approved pull request waits for a maintainer.
- **A check counts by its latest run.** GitHub shows a pull request as failed when a run was cancelled, even if a newer one passed. A run that was skipped doesn't replace one that ran.
- **After a push,** checks have two minutes to start. Until then, a pull request without checks waits for them.

## Its label {#label}

The label below a title is the first of these that fits:

1. **Merged** or **Closed:** it's over.
2. **Queued:** it's in the merge queue.
3. **Draft:** it's a draft.
4. **Conflicts:** it has conflicts with the branch it's meant for.
5. **Changes requested:** a reviewer requested changes, and wasn't asked to look again since.
6. **Ready to merge:** it's yours, and nothing is left but to merge it.
7. **Approved:** it's approved, and something may still be missing.
8. **In review:** someone has reviewed it. Bots don't count.
9. **Ready for review:** nobody has reviewed it yet.

## When a conversation needs you {#conversations}

Each review thread is a conversation. Everything outside the threads is one more: the description, the comments and the review summaries.

A conversation needs you when someone wrote something after you last took part, and one of these is true:

- They mentioned you.
- It's a review thread you've written in.
- It's on your pull request.

You take part by writing a comment, submitting a review, or reacting with an emoji. On someone else's pull request, a review you submit answers everything that was written before it, in the threads too.

Three things don't count:

- Resolved threads, unless someone writes in one after it was resolved.
- Bots outside review threads, unless they mention you.
- The summary of a review that approves or requests changes, unless it mentions you. PRism shows it with the approval or the request.

If you've joined someone else's pull request, new comments outside its threads show up too, but only until you've seen them.

## What gets a dot {#dot}

You choose that yourself, and [Notifications and the menu](/docs/notifications#dot) lists the kinds. A review you haven't submitted never gets one, because you started it yourself.
