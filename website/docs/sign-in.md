---
description: Connect PRism to your GitHub account, and what it's allowed to do there.
---

# Sign in
<!-- also: log in, login -->

PRism signs in through your browser, with a short code. It never sees your password.

## Connect your account {#connect}

1. On the welcome page, choose **Sign in with GitHub**. PRism shows a code.
2. Choose **Copy the code and open GitHub**, and paste the code on the page that opens. GitHub uses the account your browser is signed in to, so switch there first if you want another one.
3. Approve PRism there. It then signs you in by itself, and your pull requests come in.

If the code expires before you approve it, start again to get a new one.

::: tip Does your organisation use single sign-on?
Sign in to it in your browser before you approve PRism. Otherwise its private pull requests stay hidden. [Missing pull requests](/docs/missing-pull-requests) has the details.
:::

## What PRism asks for {#permissions}
<!-- also: scopes, OAuth -->

| Permission | What it's for |
| --- | --- |
| `repo` | Reading pull requests in private repositories |
| `read:org` | Reading which of your teams were asked to review |
| `offline_access` | Staying signed in without asking you again |

GitHub has no read-only version of `repo`, so you approve write access too. PRism never uses it: you reply, review and merge on GitHub.

## Stay signed in {#stay}
<!-- also: token, session -->

Your sign-in is kept in your computer's keychain and renews itself. You only have to sign in again if you take away PRism's access on GitHub, or don't open PRism for six months.

## Take away access {#revoke}
<!-- also: sign out, log out, disconnect -->

Open **Settings > Accounts** and choose **Review access on GitHub**. There you can see what PRism may read, and revoke it.

**Remove**, next to an account in the same place, makes PRism forget that account, its pull requests and its sign-in. Nothing changes on GitHub.
