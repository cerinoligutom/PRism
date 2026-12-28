---
description: How PRism sorts your pull requests, and when something leaves the list.
---

# The inbox

The inbox shows every open pull request that involves you, in the section that says what happens next. Each one is in one section only.

<SitePicture name="sections" alt="The inbox with the section Needs your reply open and the others folded, each with the number of its pull requests" eager />

## They need you {#need-you}

<SectionSigns group="you" />

## Nothing to do for you yet {#others}

<SectionSigns group="others" />

What someone else wrote, and what asks nothing of you, isn't in the inbox. You find it in the sidebar, under **Involves me** or **Tracked**.

::: tip Different from GitHub?
PRism has a section that GitHub doesn't have, **Needs your reply**, and a few rules of its own. For example, **Ready to merge** only has what you can merge right now. [How PRism decides](/docs/rules) has all of them.
:::

## What comes first {#order}

Each section starts with the pull request that asked something of you last. Labels, bots and pushes change nothing about it.

**Open all**, at the right of a section, opens its pull requests on GitHub, each in a tab of its own. PRism asks first when that's more than 15.

Pull requests without an update for 30 days are folded away at the end of their section. A click shows them, and you can [change the 30 days](/docs/settings#inbox).

## New and seen {#new}
<!-- also: unread, mark as read -->

Something new has a dot and a bold title. The dot goes away when you've seen it: opening a pull request is enough for what's about the pull request itself, and a conversation has to be on screen for a moment.

What it asks of you stays, because looking at a question doesn't answer it.

## When it leaves the list {#done}
<!-- also: dismiss, hide, snooze -->

- **A conversation** leaves when you reply, react with an emoji, or someone resolves the thread.
- **A review** leaves when you submit it.
- **Everything else** leaves when the pull request changes: you push a fix, ask for another look, or merge it.

If a conversation needs no answer, open it and choose **Done**, or press <kbd>d</kbd>. It comes back when someone writes again.

## Your own order {#sections}

Open the view options at the top right of the inbox. Drag a section to move it, and switch off the ones you don't need.

<SitePicture name="view-options" alt="The view options of the inbox, with a handle and a switch for each section" />

A pull request in a hidden section is still in the lists in the sidebar.

## The archive {#archive}

A pull request that was merged or closed leaves the lists. After 30 days without an update it moves to the **Archive**, and 60 days later PRism deletes its copy. You can [choose another time](/docs/settings#sync) than the 30 days. With **Never** it doesn't go to the archive, and PRism deletes its copy a year after the last update.

You can archive an open pull request yourself, with <kbd>e</kbd> or the button at its top. It stays in the archive until you take it out.
