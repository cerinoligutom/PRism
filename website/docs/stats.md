---
description: What you merged and reviewed, how long it took, and how that compares with before.
---

# Stats about your work
<!-- also: metrics, analytics -->

**Stats** in the sidebar shows how you're doing in the last 7 days, 30 days, 3 months or 12 months, compared with the same time before. Only you see it.

<SitePicture name="stats" alt="The page Stats for 12 months, with how many pull requests were merged and reviewed and how long that took" eager />

## The six numbers {#numbers}
<!-- also: cycle time, lead time -->

<WorkStats />

Times are the median: half took longer, half didn't, so one slow pull request changes little. Bots never count.

## Better or worse {#change}

Below each number is the change from the time before. Green is better and amber is worse.

Fewer merged or reviewed pull requests are grey and never a warning, because a holiday isn't a problem.

## Below the numbers {#below}

The charts show the same by day, week or month. The last bar is pale because its time isn't over yet. Then come your repositories, the people you work with, and the pull requests themselves.

A click on a pull request opens it next to the page if PRism still has it, and otherwise on GitHub.

## How it's counted {#counted}

- **Every repository** your account can read counts, whether you follow it or not.
- **Ready for review** is a pull request from the moment it's opened, or from when it last stopped being a draft.
- **Being asked** only counts by name. A request to one of your teams doesn't say that it's your turn. If you're asked while it's a draft, your time starts once it's ready.
- **The change of a share** is in points: from 67% to 82% is up 15 points.
- **3 months** are 13 weeks. Days start at midnight on your computer, and today counts although it isn't over.

## The first time {#first}

PRism loads your past pull requests when you open the page for the first time, newest first, and says how far it is. After that it only fetches what changed. They stay on your computer.
