---
description: What PRism's messages mean, what to do about them, and how to report a problem.
---

# When something's wrong
<!-- also: errors, bugs, crashes, troubleshooting -->

PRism says at the bottom of the sidebar when it can't look for changes. Until it can again, you see how things were the last time.

## What the messages mean {#messages}

| It says | What to do |
| --- | --- |
| Offline | Check your connection. PRism tries again by itself. |
| GitHub has a problem | Wait. [GitHub's status page](https://www.githubstatus.com) says more. |
| Limited by GitHub | Wait. GitHub allows a number of requests per hour, and PRism goes on when there's room again. |
| Signed out | Open **Settings > Accounts** and choose **Sign in again**. |
| Can't read the sign-in | Unlock your keychain. On a Mac, choose **Always Allow** if it asks. |
| Sync failed | PRism tries again soon. If it stays that way, please report it. |

A problem with one account never stops the others.

## Some pull requests are missing {#missing}

[Missing pull requests](/docs/missing-pull-requests) has the reasons, and what to do.

## No notifications, or no icon {#quiet}

[Notifications and the menu](/docs/notifications#none) says where to allow them, and what GNOME needs.

## Report a problem {#report}

In PRism, choose **Settings > About and updates > Report**, or [open an issue](https://github.com/cerinoligutom/PRism/issues/new/choose). Say what you did, what you expected and what happened.

PRism writes a log that often helps to find the reason, `prism.log`:

| System | Folder |
| --- | --- |
| macOS | `~/Library/Logs/PRism/` |
| Windows | `%LOCALAPPDATA%\PRism\Logs\` |
| Linux | `~/.cache/PRism/`, or below `$XDG_CACHE_HOME` if it's set |

When it's larger than 1 MB, PRism starts a new one the next time you open it, and keeps the last as `prism.old.log`.

The log has neither your sign-in nor text from pull requests, but an error from GitHub can name an organisation. Issues are public, so read the lines before you paste them.
