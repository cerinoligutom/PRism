# 0034 - Authentication: sign in with GitHub through the OAuth device flow

- **Status:** Accepted
- **Date:** 2026-12-23
- **Issue:** [#476](https://github.com/cerinoligutom/PRism/issues/476)
- **Deciders:** @cerinoligutom

## Context

ADR 0005 chose Personal Access Tokens because the usual OAuth flow needs a server, and left the device flow for later. Tokens turned out to be the hardest part of setting PRism up. People have to pick between two kinds, tick permissions PRism can't check, paste a secret into a form, and do it all again when it expires.

GitHub is also moving apps to short-lived tokens. From 5 January 2027 a newly registered OAuth app or GitHub App only gets access tokens that expire, so whichever app PRism registers has to renew them.

## Decision drivers

- Nobody should have to create, paste or rotate a token.
- PRism has no server, and anything shipped in a desktop binary can be extracted, so the flow can't depend on a secret.
- The dashboard has to show all of someone's pull requests, across every organisation they work in.
- Token material stays out of plaintext files, logs, telemetry and the UI, as in ADR 0005.
- Renewing a token must be invisible, and a dropped connection must never sign anyone out.

## Considered options

1. **OAuth app with the device flow.** PRism shows a code, the person enters it on GitHub, and PRism polls for the result. Needs only a public client ID.
2. **OAuth app with the redirect flow.** The browser hands the result back to the app, so there's no code to type. GitHub requires the client secret for the exchange even with PKCE, and a desktop app can't keep one.
3. **GitHub App with the device flow.** Offers read-only permissions, but reaches private repositories only where someone has installed the app. Every organisation would need an install before its pull requests show up.
4. **Keep tokens, alone or next to OAuth.** Leaves the setup problem in place, or adds a second path to build, test and explain.

## Decision

We will go with **Option 1**, and remove token entry completely.

### Signing in

- Only the user code reaches the UI. The device code and the tokens stay in the Rust core.
- PRism asks for `repo` and `read:org` and can't work without either. It also asks for `offline_access`, so tokens expire and renew the same way whatever the OAuth app's own setting is. `read:user` is dropped, because none of PRism's queries need it.
- GitHub approves the request as whoever the browser is signed in as, so PRism looks the user up every time. Connecting someone who's already connected is refused, and signing in again has to be the same user. Neither changes anything that's stored.
- The OAuth app is registered on github.com, so that's the only host PRism can sign in to. The client ID is a constant in `src-tauri/src/auth/oauth.rs`.

### Storing and renewing

- Tokens stay in the OS keychain, as in ADR 0005. The entry now holds the access token and the refresh token together. An entry in the old format is a token from before this ADR.
- When GitHub rejects an access token, the client renews it and repeats the request once.
- GitHub accepts each refresh token once, so losing the reply to a renewal signs the account out. Renewals run one at a time, on a task that outlives the request that asked for them, and save the new pair before anything uses it.
- A renewal only replaces the credential it started from. Removing the account or signing in again while it runs wins.
- If GitHub refuses a refresh token, PRism checks the keychain again before giving up. Development and release builds share keychain entries, so the other one may have renewed first.
- Failing to reach GitHub is a sync error like any other. Only a refusal from GitHub leads to "Sign in again".

### Organisations that limit access

An organisation can block OAuth apps, and one with single sign-on only accepts tokens approved during an active session. GitHub answers a query that touches either with the data it can give plus an error for each part it can't. The client now accepts such an answer, and treats a 403 as a refusal unless GitHub says it's a rate limit. A blocked organisation hides its own pull requests and nothing else.

## Consequences

### Positive

- Connecting an account takes a short code and one approval. There are no permissions to choose and no expiry dates to track.
- An access token works for eight hours. A refresh token lapses after six months without use.
- Anyone can see and revoke PRism's access on one GitHub page.
- One unreadable or deleted repository no longer fails the whole sync.

### Negative

- `repo` includes write access, and OAuth apps have no read-only alternative for private repositories. PRism never writes, but a stolen token could. A fine-grained token could be limited to reading, so this gives up some protection. The sign-in screen says so before anyone approves.
- Organisations created recently restrict OAuth apps by default. Their private pull requests stay hidden until an owner approves PRism.
- A pull request that becomes unreadable leaves the dashboard, and its read and archive state goes with it.
- GitHub Enterprise Server accounts can't be added or signed in again. ADR 0016 had left those hosts untested, and its section on them no longer applies.
- A fork that ships its own builds needs its own OAuth app and client ID.
- PRism can't revoke tokens itself, because GitHub asks for the client secret. Removing an account deletes PRism's copy, and revoking happens on GitHub.

### Neutral / follow-ups

- Accounts added with a token keep syncing until GitHub rejects it. Signing in again converts the account in place and keeps its read and archive state.
- Enterprise hosts could come back with a client ID per host, since GitHub Enterprise Server supports the device flow.
- The reauth flow in ADR 0019 still applies. The dialog signs in instead of taking a token.

## References

- ADR [0005](0005-pat-auth-and-keychain-storage.md) - superseded by this one.
- ADR [0016](0016-unified-multi-account-dashboard.md), ADR [0019](0019-error-handling-and-reauth-flow.md).
- [RFC 8628](https://datatracker.ietf.org/doc/html/rfc8628) - the device authorisation grant.
- GitHub docs: [authorising OAuth apps](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [scopes](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps), [OAuth app access restrictions](https://docs.github.com/en/organizations/managing-oauth-access-to-your-organizations-data/about-oauth-app-access-restrictions).
