# FAQ

This page grows with the project. Open a [chore-template issue](https://github.com/cerinoligutom/PRism/issues/new/choose) to suggest additions.

## Is PRism read-only?

V1, yes. PRism observes and surfaces state; all write actions (approve, comment, merge, request changes, resolve threads) happen on GitHub via the "Open in browser" jump on every PR row. See [Architecture](Architecture) and PRD §5.8.

## Why polling and not webhooks?

V1 has no hosted backend, which a webhook callback needs. PRism asks GitHub what changed and only fetches that, which keeps it inside the rate-limit budget. See ADR [0004](https://github.com/cerinoligutom/PRism/blob/main/docs/adr/0004-sync-polling-with-etag.md) and ADR [0035](https://github.com/cerinoligutom/PRism/blob/main/docs/adr/0035-sync-changed-pull-requests-individually.md).

## Why does GitHub ask me to approve write access?

Reading pull requests in private repositories takes the `repo` scope, and GitHub has no read-only version of it for OAuth apps. PRism never writes to GitHub. See ADR [0034](https://github.com/cerinoligutom/PRism/blob/main/docs/adr/0034-sign-in-with-github-device-flow.md).

## Why are some of my organisation's pull requests missing?

Two GitHub settings can hide an organisation's private repositories from PRism. Its public ones still show up.

- **App restrictions** are on by default for new organisations, and an owner has to approve PRism. In PRism, open **Settings -> Accounts -> Review access on GitHub**, then click **Request access** next to the organisation.
- **Single sign-on** has to be active in your browser when you approve PRism. Sign in to the organisation there, then use **Sign in again** in **Settings -> Accounts**. If its pull requests are still missing, revoke PRism on GitHub and sign in once more.

## Where does my token live?

Exclusively in the OS keychain — macOS Keychain, Windows Credential Manager, or libsecret on Linux. Never in plaintext files, logs, or telemetry. See ADR 0034 and PRD §7.4, §8.4.

## How do I take away PRism's access?

Open **Settings -> Accounts -> Review access on GitHub** and revoke it there. **Remove** deletes the account and its token from your computer, but only GitHub can cancel the access itself.

## Does PRism work with GitHub Enterprise?

Enterprise Cloud organisations on github.com work like any other. Enterprise Server and ghe.com don't, because PRism can only sign in to github.com. See ADR 0034.

## How fresh is the data I see?

Default sync interval is 5 minutes, configurable from 30 seconds up to 1 hour, plus a Manual option that disables auto-sync entirely (Cmd+R or the Refresh button still trigger a cycle on demand). The app shows a "last synced N ago" indicator at all times — if sync is failing, you'll see it. See PRD §8.3 and ADR 0004.
