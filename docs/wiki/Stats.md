# Stats

PRism has numbers in two places: at the top of an opened pull request, about that one, and on the page Stats, about your own work. Bots count in neither. Where a number says how long something takes, it's the median: half of them were faster, so one slow pull request changes little.

## An opened pull request

| Stat | What it says |
| --- | --- |
| Open for, Merged after, Closed after | From opening it until now, or until it was merged or closed |
| First review | From being ready for review until someone else's first review |
| Answers take | How long someone else's answer in a thread takes |
| Oldest thread | How long the oldest open thread has been open. It's amber after a week. |
| Resolved | How many of the review threads are resolved |
| Comments | What people wrote, in threads and beside them |
| Reviews | How many were submitted, and what they said |
| People | Everyone who commented or reviewed |

A stat without a value is left out, except the first review: that nobody has reviewed it yet is worth knowing.

## Your own work

The page Stats is about the last 7 days, 30 days, 3 months or 12 months, and compares them with the same time before. Three months are 13 weeks. Days start at midnight on your computer, and the current day, week or month counts although it isn't over.

| Stat | What it says |
| --- | --- |
| Merged | Pull requests you opened that were merged |
| Reviewed | Other people's pull requests you reviewed. Each counts once, however many reviews you submitted. |
| Approved first try | The share of your merged ones where nobody requested changes, out of those that someone else had reviewed |
| Time to merge | From being ready for review until it's merged |
| First review after | From being ready for review until someone else's first review |
| You review after | From being asked until you review |

A pull request is ready for review from the moment it's opened, or from when it last stopped being a draft. If you're asked to review a draft, your time starts once it's ready. A request to one of your teams doesn't count, because it doesn't say that it's your turn.

Merging or reviewing more than before is green. Less is grey and never a warning, because a holiday isn't a problem. For the other four, better than before is green and worse is amber. The change of a share is in points: from 67% to 82% is up 15 points.

Below are the same numbers by day, week or month, by repository and by person, and the pull requests themselves. A click on one opens it next to the page if PRism still has it, and otherwise on GitHub.

### Where they come from

PRism asks GitHub for the pull requests you opened and those you reviewed, in every repository your account can read, whether you track it or not. The first time it loads the time you chose and the same time before it, newest first, and the page says how far it is. They stay on your computer, so after that only what changed is fetched. [Architecture](Architecture#past-pull-requests) describes how.
