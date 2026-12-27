<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/design/logo-dark.svg">
  <img src="docs/design/logo-light.svg" alt="PRism's logo" width="112" height="112">
</picture>

# PRism

**See where you're needed.**

A desktop app that collects every GitHub pull request that involves you, and says what each one asks of you.

[![Latest version](https://img.shields.io/github/v/release/cerinoligutom/PRism?include_prereleases&sort=semver&label=version)](https://github.com/cerinoligutom/PRism/releases)
[![Platforms](https://img.shields.io/badge/platforms-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-555)](#install)
[![Licence](https://img.shields.io/github/license/cerinoligutom/PRism?label=licence)](LICENSE)

[Install](#install) - [Wiki](https://github.com/cerinoligutom/PRism/wiki) - [FAQ](https://github.com/cerinoligutom/PRism/wiki/FAQ) - [Development](DEVELOPMENT.md)

</div>

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/overview-dark.webp">
<img src="docs/screenshots/overview-light.webp" alt="PRism's window. On the left the inbox, sorted into sections such as Needs your reply and Needs your review. On the right the pull request that's open, with its threads, reviewers, checks and stats, and the first conversation that waits for an answer."></picture>

GitHub lists the pull requests that want something from you. PRism adds what that is: who's waiting, in which file and line, since when, and what they wrote. It runs on macOS, Windows and Linux.

## Where you're needed

Each pull request says what it asks of you, with a line for each thing: a reply, a mention, a review, a failed check or a conflict. Click a line, and the pull request opens right there.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/asks-dark.webp">
<img src="docs/screenshots/asks-light.webp" alt="Four pull requests. The first is approved and ready to merge. In the second, 2 checks failed and farah-h requested changes. In the third, ben-okafor replied in worker.rs line 142 and chi asks something in scheduler.rs line 88, both with their words. In the fourth, emeka asked for a review 5 hours ago."></picture>

## Sorted by what happens next

What needs your reply, your review or a fix comes first, then what's ready to merge, then what waits for someone else. A dot marks what's new to you. **Open all** opens a whole section on GitHub.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/sections-dark.webp">
<img src="docs/screenshots/sections-light.webp" alt="The inbox with its eight sections: Needs your reply, which is open and has four pull requests, Needs your review, Needs action, Ready to merge, Needs your teams' review, Waiting for review or checks, Your drafts and Merging. Each has its number of pull requests, how many are new, and Open all."></picture>

## The conversation, with its code

An opened pull request starts with the threads that wait for you, in full and with the lines they're about. **Reply on GitHub** opens the thread there. If there's nothing to say, choose **Done**: the thread leaves your list, and comes back when someone writes again.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/conversation-dark.webp">
<img src="docs/screenshots/conversation-light.webp" alt="Three review threads, each with its file and line, the changed code and every comment. Below each are the buttons Reply on GitHub and Done."></picture>

## How a pull request is going

Its threads, reviewers and checks are on top. Below them you see how long it's been open, how long it waited for its first review, how fast answers come, and how old the oldest open thread is.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/signals-dark.webp">
<img src="docs/screenshots/signals-light.webp" alt="The top of a pull request. Changes were requested 4 hours ago. 7 of 12 threads are resolved and 3 need you, none of 3 reviewers approved, all 12 checks passed. It's been open for 3 days, the first review took 2 days and 18 hours, and answers take 2 hours."></picture>

## In the menu bar, and in notifications

Close the window, and PRism keeps looking for changes. Its icon shows how many pull requests have something new, and its menu opens each at the place it's about. The icon is in the menu bar on macOS, next to the clock on Windows, and in the top bar or panel on Linux. If you like, PRism opens when you log in.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/menu-dark.webp">
<img src="docs/screenshots/menu-light.webp" alt="The menu of PRism's icon in the menu bar of macOS. On top are the pull requests with something new, then a line for each section with its number. Needs your review is open and lists eight pull requests."></picture>

A notification says who wants what, and where.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/notification-dark.webp">
<img src="docs/screenshots/notification-light.webp" alt="A notification on macOS: ben-okafor replied in worker.rs line 142, the title and number of the pull request, and the reply itself."></picture>

## How you're doing

What you merged and reviewed in the last 7 days, 30 days, 3 months or 12 months, how long it took, and how that compares with the time before. Further down you see it by repository and by person.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/stats-dark.webp">
<img src="docs/screenshots/stats-light.webp" alt="The page Stats for 12 months: how many pull requests were merged and reviewed, how many were approved at the first try, how long merging, the first review and your own reviews took, a chart of each month, and a table of the repositories."></picture>

## Lists, filters and your own views

There's a list for what you wrote, what you were asked to review, what's assigned to you and everything else you're in. Narrow it down with words and filters such as `is:failing` or `author:ada`, and **Save as view** puts the result in the sidebar. Track a repository to see its other open pull requests too.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/search-dark.webp">
<img src="docs/screenshots/search-light.webp" alt="The list Authored by me with the filter is:failing, grouped by repository. Above it are buttons for common filters, Save as view, and the choices for sorting and grouping."></picture>

## What you missed

**Activity** lists what needed you, newest first, including what's over by now. You can also see only what still needs you, or mark all of it as seen.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/activity-dark.webp">
<img src="docs/screenshots/activity-light.webp" alt="The page Activity. Under Today are approvals, failed checks, requested changes, comments and review requests, each with the person, their words, the pull request and the time."></picture>

## Every icon explains itself

Point at an icon, a label, a bar or a face, and a tooltip says what it means. The guide in the app takes a row apart and explains every icon, label, colour and count.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/guide-dark.webp">
<img src="docs/screenshots/guide-light.webp" alt="The guide. A row of the inbox has nine numbers on it, and below it is what each part means: something new, its state on GitHub, the title and its labels, threads, reviewers, checks, where it stands, what it is, and what it asks of you."></picture>

## Make it yours

Drag the sections into another order and switch off those you don't need. Choose the theme, how close together the rows are, and the accent colour. In the settings you also decide what gets a dot and a notification, and what the menu shows.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/yours-dark.webp">
<img src="docs/screenshots/yours-light.webp" alt="On the left the view options of the inbox, with the density and a list of the sections to drag and switch off. On the right the settings for the theme, the density and the accent colour."></picture>

<table>
  <tr>
    <th width="50%">Without the mouse</th>
    <th width="50%">All your accounts</th>
  </tr>
  <tr>
    <td>
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/keyboard-dark.webp">
        <img src="docs/screenshots/keyboard-light.webp" alt="The list of keyboard shortcuts, for example j and k to move through a list, o to open a pull request on GitHub, d to mark a conversation as done and e to archive.">
      </picture>
    </td>
    <td>
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/accounts-dark.webp">
        <img src="docs/screenshots/accounts-light.webp" alt="The sidebar with the choice between all accounts, Personal and Work.">
      </picture>
    </td>
  </tr>
  <tr>
    <td>Every list works from the keyboard. Press <code>?</code> to see all keys.</td>
    <td>Sign in to several GitHub accounts, and see their pull requests together or one account at a time.</td>
  </tr>
</table>

## PRism only reads

You reply, review and merge on GitHub, one click away. PRism never changes anything there. It has no server of its own and no telemetry: it talks to GitHub straight from your computer, and to nobody else. What it fetches is kept on your computer, and your sign-in in the system's keychain.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/access-dark.webp">
<img src="docs/screenshots/access-light.webp" alt="The settings say what PRism can access: it asks for repo and read:org, because GitHub has nothing smaller that includes private pull requests and your teams, and it never makes changes. The sign-ins are in the macOS keychain."></picture>

## Install

Version 2 is in alpha. The newest one is at the top of the [Releases page](https://github.com/cerinoligutom/PRism/releases), and later ones install from inside the app.

| System | File |
| --- | --- |
| macOS 13.3 or later, Apple silicon | `PRism_X.Y.Z_aarch64.dmg` |
| macOS 13.3 or later, Intel | `PRism_X.Y.Z_x64.dmg` |
| Windows 10 or later | `PRism_X.Y.Z_x64-setup.exe`, or `PRism_X.Y.Z_x64_en-US.msi` for everyone on the computer |
| Ubuntu 24.04, Debian 13 or later | `PRism_X.Y.Z_amd64.deb` |
| Fedora 40 or later | `PRism-X.Y.Z-1.x86_64.rpm` |
| Other Linux with glibc 2.39 or later | `PRism_X.Y.Z_amd64.AppImage` |

On macOS, PRism is signed and checked by Apple. It isn't signed for Windows, so Windows shows a warning: choose **More info**, then **Run anyway**.

[Getting Started](https://github.com/cerinoligutom/PRism/wiki/Getting-Started) goes through each step, and through signing in. PRism works with github.com. GitHub Enterprise Server isn't supported.

## Read on

- [The inbox](https://github.com/cerinoligutom/PRism/wiki/Inbox) has the exact rules: what needs you, what gets a dot, every filter and every key.
- [FAQ](https://github.com/cerinoligutom/PRism/wiki/FAQ) explains why GitHub asks for write access, and why an organisation's pull requests can be missing.
- [DEVELOPMENT.md](DEVELOPMENT.md) says how to run PRism from source, and [CONTRIBUTING.md](CONTRIBUTING.md) how changes get in.
- Bugs and ideas belong in the [issues](https://github.com/cerinoligutom/PRism/issues).

## Licence

[MIT](LICENSE)
