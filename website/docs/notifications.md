---
description: Notifications, the icon in the menu bar, and what gets a dot in PRism.
---

# Notifications and the menu
<!-- also: alerts, banners -->

Close the window, and PRism keeps looking for you. When something needs you, it says who wants what, and where.

<SitePicture name="note" alt="A notification: ben-okafor replied in worker.rs line 142, with the title of the pull request and the first words" eager />

A click opens the pull request at the place it's about. When more than three pull requests need you at once, they share one notification.

## What you hear about {#dot}

The dot, the numbers on PRism's icons and the notifications always go together. In **Settings > Inbox and notifications** you choose what they're for:

| Setting | What it's for | At first |
| --- | --- | --- |
| Conversations | Mentions, replies and comments that wait for you | On |
| Reviews | Someone asks for your review, or for another look after changes | On |
| Team reviews | One of your teams is asked to review | Off |
| Changes requested | Someone requests changes on your pull request | On |
| Problems | Failed checks, conflicts, or a branch rule that blocks your pull request | On |
| Ready to merge | Nothing is left but to merge your pull request | On |

What's off still shows in the inbox, without a dot. **Desktop notifications**, in the same place, turns all notifications off and keeps the dots.

## No notifications? {#none}

Your system may not allow them yet:

- **macOS:** System Settings > Notifications > PRism.
- **Windows:** Settings > System > Notifications.
- **Linux:** the settings of your desktop.

PRism also stays quiet while you're looking at it.

## The icon and its menu {#menu}
<!-- also: tray, taskbar, menubar -->

PRism's icon is in the menu bar on a Mac, next to the clock on Windows, and in the top bar or panel on Linux. The number is how many pull requests have something new.

<SitePicture name="menu-list" alt="The menu of PRism's icon with new pull requests on top and a line for each section" />

On a Mac, a click on the icon opens the menu. On Windows and Linux a click opens the window, and a right click the menu.

- **At the top is what's new,** the newest first. When it's more than 15 pull requests, the others open from a line such as "5 more".
- **Below is a line for each section that needs you,** in the order of your inbox, with the number of its pull requests. It opens them, with a dot on what's new, or the word "new" on Windows and Linux. After 30, the last line opens PRism for the rest. Sections that are empty or switched off have no line.
- **At the foot** you can open PRism, look for changes at once with **Sync now**, and quit.

Choose a pull request, and PRism opens it at the place it's about. On a Mac, point at one to see who wants what. When PRism can't look for changes, the menu says why at the top.

[In the settings](/docs/settings#background) you choose how the menu is laid out, how many pull requests it shows, and what's at the end of each line.

::: warning GNOME hides such icons.
On Linux with GNOME, the icon needs an extension such as AppIndicator. Ubuntu has one already. Without the icon, PRism quits when you close its window, because you couldn't open it any more.
:::

## Close and quit {#quit}

Closing the window doesn't quit PRism. To quit it, choose **Quit PRism** in the menu, or press <kbd>Cmd+Q</kbd> on a Mac.

On Windows and Linux you can turn the icon off, and then closing the window quits PRism.

## Start with your computer {#login}
<!-- also: autostart, startup -->

Turn on **Open PRism when you log in** in **Settings > Inbox and notifications**. It then starts in the background, without its window. On Windows and Linux the window opens when the icon is turned off or can't be seen.

Your system keeps this setting, so you can change it there too: on a Mac in **System Settings > General > Login Items**, on Windows in the Task Manager under **Startup apps**, and on Linux in the settings of your desktop. If macOS doesn't allow it yet, PRism says so, with a button that opens the right page.
