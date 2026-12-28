---
description: What to do when pull requests of your organisation don't show up in PRism.
---

# Missing pull requests

Your own pull requests are there, but the ones of your organisation aren't? Then a setting on GitHub hides its private repositories from PRism. There are two, and both can be solved.

## Your organisation has to approve PRism {#restrictions}
<!-- also: third-party access -->

Many organisations only let in apps that an owner has approved.

1. In PRism, open **Settings > Accounts** and choose **Review access on GitHub**.
2. On that page, find your organisation and choose **Request access** next to it.
3. Choose **Request approval from owners**.

Once an owner has approved PRism, the pull requests come in with the next sync.

## Your organisation uses single sign-on {#sso}
<!-- also: SSO, SAML -->

GitHub only shows PRism its private repositories if you were signed in to the organisation when you approved PRism.

1. Sign in to your organisation in your browser, for example by opening one of its repositories.
2. In PRism, open **Settings > Accounts** and choose **Sign in again**.

Still missing? Choose **Review access on GitHub**, revoke PRism there, and sign in once more.

## It's not an organisation {#other}

- **It doesn't involve you.** The inbox only has pull requests that need something from you, or that are yours. For all the open ones of a repository, [follow it](/docs/accounts#repositories).
- **It was merged or closed.** Then it has left the lists, and is in the archive after a while.
- **Its section is hidden.** The view options of the inbox show which sections are switched off.
- **You're looking at one account.** The menu at the top of the sidebar says which.
- **It's folded away.** Pull requests without an update for 30 days are at the end of their section.
