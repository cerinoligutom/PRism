# FAQ

This page grows with the project. Open an [issue](https://github.com/cerinoligutom/PRism/issues/new/choose) to suggest additions.

## Is PRism read-only?

Yes. PRism only reads from GitHub. Commenting, reviewing and merging happen on GitHub, one click away. It doesn't show diffs beyond the lines a thread is about, and it works with github.com only. See [Architecture](Architecture).

## Why polling and not webhooks?

PRism has no hosted backend, which a webhook callback needs. It asks GitHub what changed and fetches only the pull requests whose details changed, which keeps it inside the rate-limit budget. Sync runs every minute by default and when you come back to the window; see [Architecture](Architecture#sync).

## Why does GitHub ask me to approve write access?

Reading pull requests in private repositories takes the `repo` scope, and GitHub has no read-only version of it for OAuth apps. PRism also asks for `read:org` to resolve teams and `offline_access` to renew the sign-in without asking you again. PRism never writes to GitHub. [README](https://github.com/cerinoligutom/PRism#first-launch) covers the scopes.

## Why are some of my organisation's pull requests missing?

Two GitHub settings can hide an organisation's private repositories from PRism. Its public ones still show up.

- **App restrictions** are on by default for new organisations, and an owner has to approve PRism. Open **Settings -> Accounts -> Review access on GitHub** and ask for access there.
- **Single sign-on** has to be active in your browser when you approve PRism. Sign in to the organisation there, then use **Sign in again** in **Settings -> Accounts**. If its pull requests are still missing, revoke PRism on GitHub and sign in once more.

## Where does my token live?

Only in the OS keychain: macOS Keychain, Windows Credential Manager, or libsecret on Linux. PRism keeps one entry per account under the service `com.zeferinix.prism`, and never writes tokens to files, logs, or telemetry.

## How do I take away PRism's access?

Open **Settings -> Accounts -> Review access on GitHub** and revoke it there. **Remove** deletes the account, its pull requests, what you've seen, done and archived, and the sign-in in the keychain. Nothing changes on GitHub.

## Does PRism work with GitHub Enterprise?

PRism works with github.com only. Enterprise Cloud organisations on github.com work like any other. Enterprise Server and ghe.com don't, because PRism only signs in to github.com.

## How fresh is the data I see?

PRism looks for changes every minute by default, and also when you come back to the window. In **Settings -> Sync** you can choose another interval between 30 seconds and 1 hour, or Manual, where PRism only syncs when you press Cmd+R (Ctrl+R on Windows and Linux) or choose **Sync now**. The line at the bottom of the sidebar says how long ago PRism last synced, or what went wrong.

## Does PRism keep running when I close its window?

Yes. It goes on looking for changes and sends notifications. To quit it, choose **Quit PRism** in the menu of its icon, or press Cmd+Q on macOS.

On Windows and Linux, PRism only keeps running while its icon can be seen, because without the icon you couldn't open or quit it any more. If you'd rather have it quit when you close the window, turn the icon off in **Settings -> Inbox and notifications**, under **In the background**. GNOME shows such icons only with an extension such as AppIndicator, so without one closing the window quits PRism there.

## How do I open PRism when I log in?

Turn on **Open PRism when you log in** in **Settings -> Inbox and notifications**, under **In the background**. PRism then starts without its window. On Windows and Linux it starts with its window when its icon is turned off or can't be seen.

The system keeps this setting, so you can also change it there: on macOS in **System Settings -> General -> Login Items**, on Windows in the Task Manager under **Startup apps**, and on Linux in your desktop's settings for autostart. If macOS doesn't allow it, PRism says so and has a button that opens the right page.

## Why is a pull request in another section than on GitHub?

PRism has its own rules for what happens next, including a "Needs your reply" section and different handling of ready to merge, new review requests, checks and merge permissions. [The inbox](Inbox#sections) lists the differences.

## How do I get rid of a conversation that needs no answer?

Open the pull request and choose **Done** on that conversation. It leaves the list and comes back when someone writes again.

## What happens to the data of version 1?

On first start, PRism takes over version 1's accounts, settings and tracked repositories once. The old `prism.sqlite` file stays where it is; everything else is fetched again. [Getting Started](Getting-Started#your-data) has the database locations.
