---
description: Find pull requests with words and filters, and save a search as a view.
---

# Search and your own views

The inbox, every list and the archive have a search field. Press <kbd>/</kbd> to get there.

<SitePicture name="search" alt="The list Authored by me with the filter is:failing, grouped by repository" eager />

## Words {#words}

Type any words. Each one has to be in the title, the repository, the author, the branch or the number.

## Filters {#filters}

| Filter | What it finds |
| --- | --- |
| `is:new` | Something new |
| `is:failing`, `is:running` | At least one check failed, or is still running |
| `is:draft`, `is:changes`, `is:approved`, `is:queued` | Drafts, changes requested, approved, in the merge queue |
| `is:conflicts` | Conflicts with the branch it's meant for |
| `is:unresolved` | Open threads |
| `is:unassigned` | Nobody was asked to review it, and nobody did |
| `is:stale` | No update for a week |
| `author:ada` | Written by this person |
| `reviewer:ben` | This person or team was asked to review, or has reviewed |
| `repo:web`, `repo:acme/web` | In this repository |
| `label:bug` | With this label |

- **A part of a name is enough:** `repo:web` finds `acme/web-tools` too.
- **In quotes it's the whole name:** `repo:"web"`, `label:"good first issue"`.
- **A minus turns it around:** `-label:dependencies` leaves those out.

## Sort and group {#sort}

Above a list you choose its order: recently updated, newest, oldest, or longest in its status. You can group it by repository too.

## Your own views {#views}
<!-- also: saved searches -->

1. In a list, set a search, an order or a group.
2. Choose **Save as view** and give it a name.

The view is in the sidebar from then on, with the number of its pull requests. When you change its search, **Update view** keeps the change. You can also rename or delete it there.

For example, `is:unassigned -is:draft` in **Tracked** is a list of everything that still needs a reviewer.
