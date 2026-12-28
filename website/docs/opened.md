---
description: What you see when you open a pull request in PRism, from the threads that wait for you to its stats.
---

# An opened pull request

A click on a row opens it next to the list, or over it when the window is too narrow for both. What needs you comes first, with the code it's about, so you often know the answer before you're on GitHub.

<SitePicture name="window" alt="PRism's window with the inbox on the left and an opened pull request on the right" eager />

## At a glance {#top}

At the top are its state and its label, then threads, reviewers and checks, and its stats.

<SitePicture name="signals" alt="The top of a pull request with its threads, reviewers, checks and eight stats" />

<PaneStats />

A stat without a value is left out, except the first review: a dash means that nobody has reviewed it yet.

## What needs you {#needs-you}

Below come the conversations that wait for you, in full and with the lines they're about. New comments are marked.

<SitePicture name="thread" alt="A review thread with the changed code, three comments, and the buttons Reply on GitHub and Done" />

- **Reply on GitHub** opens that comment in your browser.
- **Done** hides the conversation until someone writes again.

PRism only reads. You reply, review and merge on GitHub, and an arrow on a button means that it opens there.

## Everything else {#rest}

The bar below the stats jumps to each part:

- **Threads:** the open ones, oldest first, and the resolved ones.
- **Discussion:** the description, the comments and the review summaries.
- **Reviewers:** who was asked, and what they said.
- **Checks:** which passed, failed or are still running.
- **Timeline:** what happened, in order.

At the top right you can copy its link, archive it, or open it on GitHub. <kbd>Esc</kbd> closes it.
