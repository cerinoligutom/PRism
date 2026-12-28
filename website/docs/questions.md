---
description: Short answers to what people ask about PRism.
---

# Questions
<!-- also: FAQ, help -->

Short answers to what people ask most. If yours is missing, [ask on GitHub](https://github.com/cerinoligutom/PRism/issues/new/choose).

## Does PRism change anything on GitHub? {#read-only}

No. It only reads. You reply, review and merge on GitHub, one click away.

## Then why does GitHub ask me to approve write access? {#write-access}

Because GitHub has no permission that only reads private pull requests. The smallest one that includes them also allows changes. PRism never makes any, and you can [read its code](https://github.com/cerinoligutom/PRism) to check.

## Does it show the changes? {#changes}

Only the lines a thread is about. For the whole diff, press <kbd>o</kbd> to open the pull request on GitHub.

## What does it cost? {#price}
<!-- also: price, pricing, free -->

Nothing. PRism is free and open source, under the MIT licence.

## Does it work with GitHub Enterprise? {#enterprise}
<!-- also: GHES, GitLab, Bitbucket -->

With Enterprise Cloud on github.com, yes. Enterprise Server and ghe.com don't work, because PRism only signs in to github.com.

## How fresh is what I see? {#fresh}

PRism looks for changes every minute, and when you come back to its window. Press <kbd>Cmd+R</kbd>, or <kbd>Ctrl+R</kbd> on Windows and Linux, to look at once. The line at the bottom of the sidebar says how long ago it last did. You can choose [another interval](/docs/settings#sync).

## Why is a pull request in another section than on GitHub? {#sections}

PRism has its own rules for what happens next, and a section GitHub doesn't have, **Needs your reply**. [How PRism decides](/docs/rules#github) lists the differences.

## How do I get rid of a conversation that needs no answer? {#done}

Open it and choose **Done**. It leaves the list, and comes back when someone writes again.

## Does PRism keep running when I close its window? {#background}

Yes, so it can tell you when something needs you. Choose **Quit PRism** in the menu of its icon to quit it. [Notifications and the menu](/docs/notifications#quit) has the details for each system.

## Can I open a pull request in PRism from a link? {#links}

Yes. A link such as `prism://pr/acme/web/482` opens that pull request in PRism, or on GitHub if PRism doesn't have it.

## Can I use PRism on my phone? {#phone}
<!-- also: iOS, Android, mobile -->

No, PRism only runs on macOS, Windows and Linux.

## What happens to my data from version 1? {#version-1}
<!-- also: upgrade, migrate -->

When version 2 starts for the first time, it takes over your accounts, settings and tracked repositories. The rest is fetched again. The old file, `prism.sqlite`, stays where it is, in [the same folder](/docs/your-data#database) as the new one.
