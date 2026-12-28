# Releasing

How a PRism release gets cut, from the version number to the update that people are offered. A pre-release such as `2.0.0-alpha.1` takes the same way and is how a version gets tried first; see [Pre-releases](#pre-releases).

## One-time setup (before the first release)

These steps happen once per repository. Do them before cutting the first release.

### 1. Make the signing key

Every update is signed with PRism's own key, and an installed PRism takes no other. That's separate from the certificate that macOS looks for, which is the next step. The owner makes the key:

```bash
pnpm tauri signer generate -w ~/.tauri/prism-updater.key
gh secret set TAURI_SIGNING_PRIVATE_KEY --repo cerinoligutom/PRism < ~/.tauri/prism-updater.key
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD --repo cerinoligutom/PRism
```

The first command asks for a new password, and the last one for the same password. The public half is in `~/.tauri/prism-updater.key.pub`. It goes into `src-tauri/tauri.conf.json` as `plugins.updater.pubkey`, in a pull request with a title such as `chore(tauri): updater pubkey`.

Keep `~/.tauri/prism-updater.key` and the password in a password manager. Without them, nobody's PRism can be updated any more, and everyone has to install it by hand again.

To replace the key while you still have the old one, release one version that holds the new public key and is signed with the old one, and change the two secrets after that. The last job of `release.yml` complains about that one version, because its files are signed with another key than the one it holds. Publish it all the same.

### 2. Get a certificate and a key from Apple

On macOS, PRism is signed with a certificate from Apple, and Apple checks every version before it's out. Without that, macOS blocks the first start, and the keychain asks again after every update. `release.yml` stops when one of the four secrets below is missing.

Both take a membership in the [Apple Developer Program](https://developer.apple.com/programs/enroll/), which costs US$99 a year. Only the person who holds it can make the certificate. Wait for Apple's email that confirms it, then open <https://developer.apple.com/account> and accept the agreement if there's one waiting.

**The certificate:**

1. Make a key, and a request for a certificate that belongs to it:

   ```bash
   mkdir ~/prism-certificate && cd ~/prism-certificate &&
   openssl req -new -newkey rsa:2048 -nodes -keyout key.pem -out PRism.certSigningRequest -subj "/CN=PRism"
   ```

2. Open <https://developer.apple.com/account/resources/certificates/add>. Under **Software**, select **Developer ID Application**, then choose **Continue**. If it asks for a **Developer ID Certificate Intermediary**, select **G2 Sub-CA (Xcode 11.4.1 or later)**, because the older one ends on 1 February 2027.
3. Choose **Choose File**, press Shift-Command-G, enter `~/prism-certificate` and pick `PRism.certSigningRequest`. Choose **Continue**, then **Download**. There's no need to open the downloaded file.
4. Store the certificate together with its key:

   ```bash
   cd ~/prism-certificate &&
   openssl x509 -inform der -in ~/Downloads/developerID_application.cer -out certificate.pem &&
   openssl x509 -in certificate.pem -noout -subject -enddate &&
   cat key.pem certificate.pem | base64 | gh secret set APPLE_CERTIFICATE --repo cerinoligutom/PRism
   ```

   The first line it prints has to say `Developer ID Application`. If the downloaded file has another name, put that in the command.

The certificate lasts a year. Then make a new one in the same way, with a new key. The versions that are out go on working, and the keychain stays quiet, because macOS looks at whose certificate it is, not which one. Only revoke a certificate if someone else has got hold of its key: macOS then refuses every version of PRism that was signed with it.

**The key for Apple's check:**

1. Open [Users and Access](https://appstoreconnect.apple.com/access/users) in App Store Connect and choose **Integrations**. The first time, choose **Request Access**, tick the box and choose **Submit**. Apple decides on each request, so the next step may not be there right away.
2. Choose **Team Keys**, then **Generate API Key**, or **+** if there's a key already. Enter a name, select **Developer** under **Access**, and choose **Generate**. An individual key doesn't work here.
3. Download the file of the new key. Apple offers it only once. If there's no link beside the key, load the page again.
4. Store the file:

   ```bash
   gh secret set APPLE_API_KEY --repo cerinoligutom/PRism < ~/Downloads/AuthKey_*.p8
   ```

5. Store the **Key ID** from the row of the key. The command asks for it:

   ```bash
   gh secret set APPLE_API_KEY_ID --repo cerinoligutom/PRism
   ```

6. Store the **Issuer ID** from above the list in the same way:

   ```bash
   gh secret set APPLE_API_ISSUER --repo cerinoligutom/PRism
   ```

`key.pem` and the `.p8` file are secret. Keep them until a release has been built with them, in case something has to be stored again, then delete them:

```bash
rm -r ~/prism-certificate ~/Downloads/developerID_application.cer ~/Downloads/AuthKey_*.p8
```

### 3. Change two settings on GitHub

Both are set for the official repository, so this is for a fork:

- **Settings -> Actions -> General -> Allow GitHub Actions to create and approve pull requests**: on. `prepare-release.yml` opens the release PR.
- **Settings -> Pages -> Source**: **GitHub Actions**. PRism looks for updates there. GitHub then creates the environment `github-pages`, where only `main` may publish. Leave it that way: `pages.yml` publishes from `main`, and the workflows of older releases can't replace the website.

The official website also has a domain of its own, which a fork doesn't need. **Settings -> Pages -> Custom domain** is `prism.zeferinix.com`, with **Enforce HTTPS**, and the domain's DNS has a CNAME record from `prism` to `cerinoligutom.github.io`. The website itself doesn't name the domain: `pages.yml` asks GitHub where it will be. PRism itself keeps looking for updates below `cerinoligutom.github.io/PRism/`, which leads to the same files. So if the domain is ever given up, take it out of that setting, run `pages.yml` again, and installed versions carry on. The links to it in the README, this wiki and the other documents then have to change too.

### 4. Register the OAuth app

People sign in to GitHub through an OAuth app that belongs to the project. The official one is registered to `cerinoligutom` and its client ID is in the code, so follow these steps only for a fork, or to replace the app if it's ever deleted:

1. Open <https://github.com/settings/applications/new>.
2. Fill in **Application name** with `PRism`, which people see when they approve it, and **Homepage URL** with the repository's address.
3. Repeat the homepage URL under **Redirect URI**. PRism doesn't use it, but GitHub won't save the app without one.
4. Tick **Enable Device Flow**, leave **Expire user access tokens** ticked, and register the app.
5. Copy the **Client ID** into `CLIENT_ID` in `src-tauri/crates/core/src/auth/oauth.rs` and commit it. It's public, and PRism doesn't need a client secret.

Keep the app once people are using it. Deleting it signs everyone out, and a new client ID needs a new release.

## Cutting a release

### 1. Check the current `main`

Walk [Platform-QA](Platform-QA) on macOS, Windows, and Linux before tagging.

Run `pnpm screenshots`, and look at the pictures it changed. If what they show is right, merge them before the release.

Read the docs about what's new, because no test can tell whether a sentence is still true. This lists every pull request since the last version:

```bash
git fetch --tags && git log --oneline "$(git describe --tags --abbrev=0 origin/main)..origin/main"
```

For each one that people notice, read the page about it in `website/docs/`. Correct what's no longer right before the release, because the docs go online with it. [CLAUDE.md](https://github.com/cerinoligutom/PRism/blob/main/CLAUDE.md#the-docs-stay-up-to-date) lists which page belongs to which part of the app. The changelog isn't enough for this, because it compares with the last release and leaves out what only differs between two pre-releases.

### 2. Trigger `prepare-release.yml`

GitHub Actions UI -> `Prepare release` workflow -> **Run workflow**:

- `bump`: `patch`, `minor` or `major`, counted from the last release. Pre-releases don't count. Ignored when `version` is set.
- `version`: override `X.Y.Z`, or `X.Y.Z-alpha.N` for a pre-release, without a leading `v`. The first release needs it, because there's nothing to count from: set `2.0.0`.
- `dry_run`: preview the composed notes in the workflow summary without opening a PR.

The workflow runs `pnpm bump-version` to write the version into `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and the `prism` and `prism-core` entries in `src-tauri/Cargo.lock`. Two more values in `tauri.conf.json` follow from it: the version of the `.msi`, because Windows Installer only takes numbers and `2.0.0-alpha.1` has to be `2.0.0.1` there, and the list where this PRism looks for updates. It then runs `pnpm stamp-changelog` to promote `[Unreleased]` to `[vX.Y.Z] - YYYY-MM-DD`, with a fresh empty `[Unreleased]` above. For a pre-release, the changelog stays as it is.

The workflow opens a PR titled `chore(release): vX.Y.Z` on `release/vX.Y.Z` with those changes. Its body holds the composed notes from squashed PR titles since the last `v*` tag, grouped by Conventional Commit type: Breaking, Added, Fixed, Changed, Documentation and Misc. The notes of a release go back to the release before it, over the pre-releases in between.

It refuses to run if the `vX.Y.Z` tag or the `release/vX.Y.Z` branch already exists.

### 3. Review the release PR

Choose **Approve workflows to run** in the box at the end of the PR. Until then no check starts, because GitHub asks for that when a workflow opened the PR.

Check:

- The correct version in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.lock` (run `pnpm check-version`).
- The changelog reads as you want users to see it. Its section becomes the notes of the release on GitHub, and what PRism shows under "What's new". Edit the file directly in the PR if needed; the workflow only seeded the first draft.
- No surprises in the diff.
- For 2.0.0, and only then: "Status" in the README no longer says that version 2 is in alpha.

Squash-merge to `main` and leave the title as it is. Then `tag-on-release-merge.yml` runs on the push:

- It checks that the commit is called `chore(release): vX.Y.Z`, with the version in `package.json`, and fails with both in the error otherwise. GitHub's `(#NNN)` behind the title doesn't matter.
- It pushes an annotated `vX.Y.Z` tag at the merge commit and starts `release.yml` for it. It has to start it, because GitHub doesn't start workflows for a tag that a workflow pushed.

### 4. Wait for `release.yml` to produce the draft release

`release.yml` creates a **draft** GitHub Release at the new tag, with the changelog's section as its notes, and builds for four platforms at once:

- `macos-latest`, twice: once for Intel and once for Apple Silicon -> `.dmg`, and `.app.tar.gz` for updates. Both wait for Apple's check, which mostly takes a few minutes.
- `windows-latest` -> the setup `.exe` and the `.msi`.
- `ubuntu-24.04` -> `.AppImage`, `.deb` and `.rpm`.

Next to each file is its signature, `.sig`. The last job, **Check the updates**, makes sure that every kind of installation has its file, and that all of them are signed with the key in `tauri.conf.json`. Wait for it.

### 5. Review the draft release

Open the draft in the GitHub UI and:

- Confirm each platform's artefacts are present and named correctly.
- Open a `.dmg`. The window has PRism's picture, with the app on the left and Applications on the right. If it opens as a plain folder, Finder's part was left out: check `TAURI_BUNDLER_DMG_IGNORE_CI` in `release.yml`.
- Download at least one artefact per platform and smoke-test that it launches. [Install](https://prism.zeferinix.com/docs/install#windows) says how to get past the warning on Windows.
- Edit the release notes body if the composed text needs polish.

### 6. Click Publish

Publishing the draft starts `pages.yml`. It builds the website from the code of the version that the website offers to download, so the docs always describe that version, even if `main` is ahead by then. That's the newest release, and as long as there's none, the newest pre-release. A merge to `main` doesn't change the website.

It writes the lists that PRism reads for updates into the same folder, then publishes the website and the lists on GitHub Pages in one deployment, because a deployment replaces everything that was there:

- <https://cerinoligutom.github.io/PRism/latest.json> offers the newest release. Releases look here.
- <https://cerinoligutom.github.io/PRism/prerelease.json> offers the newest version of any kind. Pre-releases look here.

The same files are at <https://prism.zeferinix.com/>, the website's own domain.

A list has an entry for every kind of installation: `darwin-aarch64-app`, `darwin-x86_64-app`, `windows-x86_64-nsis`, `windows-x86_64-msi`, `linux-x86_64-appimage`, `linux-x86_64-deb` and `linux-x86_64-rpm`. So an update is always the same kind of file that was installed. There are no entries for a system alone, such as `linux-x86_64`, because those would give a `.deb` installation an AppImage.

There are two runs of `pages.yml` each time. GitHub starts the first one with the workflow as it was at the release's tag, so all that one does is start the second on `main` and wait for it.

GitHub Pages can take ten minutes to show a new list. People who turn on **Check for updates automatically** in **Settings -> About and updates** are offered it shortly after start and every 6 hours. Nothing is installed until they choose **Install and restart**.

## Pre-releases

A pre-release is a version to try before everyone gets it. Run `prepare-release.yml` with `version` set to `X.Y.Z-alpha.N`; everything after that is the same. What's different:

- GitHub marks it as a pre-release, and its notes are what's under `[Unreleased]` at that moment.
- People who run a release are never offered it. People who run a pre-release are offered the next one, and then the release.
- The first one has to be installed by hand.
- Once there's a release, the website stays with it. What's new in a pre-release gets into the docs with the release after it.

## Smoke-testing the updater end-to-end

Two pre-releases are enough to see the whole way:

1. Publish a pre-release and install it from the releases page on each system. Try the setup `.exe` and the `.msi` on Windows, and the `.deb`, the `.rpm` and the AppImage on Linux: each is updated in its own way.
2. Open PRism, sign in, and publish the next pre-release.
3. Choose **Check now** in **Settings -> About and updates**. It says "PRism X.Y.Z is available. Installing it restarts PRism."
4. Choose **Install and restart**. PRism restarts into the new version and shows what's new in it. **About and updates** shows the new version and the build it was made from. For a `.deb` or `.rpm`, the system asks for your password first.

If the check or the update fails, the reason is in [PRism's log](https://prism.zeferinix.com/docs/problems#report). The most likely ones are a list that isn't on GitHub Pages yet, or a signature by another key.

## When things go wrong

### The build didn't start after the merge

`tag-on-release-merge.yml` failed in that case. Run it again with "Re-run failed jobs"; it doesn't mind if the tag is there already. Or start the build yourself:

```bash
gh workflow run release.yml --ref vX.Y.Z
```

### A platform leg failed in `release.yml`

The matrix uses `fail-fast: false`, so the other platforms still upload. Investigate the failed job, push a fix to `main`, then either:

- **Re-run the failed leg only**: Actions UI -> the failed workflow run -> "Re-run failed jobs". It uploads to the same draft. The fix needs to be a no-op for the already-uploaded artefacts (for example the failed leg's local toolchain issue, not a code bug).
- **Release the next version instead**: delete the draft with `gh release delete vX.Y.Z --cleanup-tag` and trigger `prepare-release.yml` with a higher version. Cleaner when the failure was a real code bug that needed a follow-up commit.

### Something's wrong with Apple's certificate or check

Only the two macOS legs fail then. Put it right and choose "Re-run failed jobs".

- **The first step fails**: it says which secret is missing, or that the certificate has expired. [Get a certificate and a key from Apple](#2-get-a-certificate-and-a-key-from-apple) says how to make them.
- **The leg is cancelled after an hour**: Apple hasn't answered yet. The first check for a new membership often takes a day or two, and later ones take minutes. Try again the next day.
- **"A required agreement is missing or has expired"**: accept it at <https://developer.apple.com/account>.
- **The status is "Invalid"**: Apple found something wrong with the app, and the log says what.

### The last job of `release.yml` failed

It names what's missing, or which files another key signed. Don't publish the draft. A missing file means that a leg didn't upload everything: run the failed leg again. Another key means that the secrets and `pubkey` in `tauri.conf.json` don't belong together: fix that and release the next version.

### The lists are wrong after publishing

The release itself is fine, but PRism doesn't offer it. See what `pages.yml` says in the Actions UI, fix it, and run it again. It builds the website and writes the lists from the releases as they are, then publishes both together:

```bash
gh workflow run pages.yml
```

The lists come from the script on `main`, so a fix there counts at once. If it's the website that can't be built from the release's code, add `-f main=true`.

### Something's wrong on the website

A correction goes online with the next release. If it can't wait, merge it and publish the website as it is on `main`:

```bash
git fetch --tags && git log --oneline "$(node scripts/website-version.ts)..origin/main"    # what goes online with it
gh workflow run pages.yml -f main=true
```

Read the list before you run the second command, because the docs on `main` may describe something that isn't out yet. The next release replaces the website again, and so does a change to an existing one.

### Need to pull a release

`gh release delete vX.Y.Z --cleanup-tag` removes both the release and the tag. Run `gh workflow run pages.yml` afterwards, and the lists and the website offer the newest version that's left. People who have the pulled version already stay on it until a higher one is out, because PRism never goes back.

## Outstanding follow-ups

Tracked separately, not blocking version 2:

- **gitleaks CI flake**: `gitleaks-action@v3` intermittently fails its license validation step on PRs (HTTP 401 on the user-lookup call). Either apply for the free OSS licence at <https://gitleaks.io>, pin the action to a pre-license version, or replace the action wrapper with the `gitleaks` binary directly in a workflow step.
- **SignPath OSS application**: would remove the Windows SmartScreen warning each release. Apply at <https://signpath.org/apply>; once approved, add a sign step to `release.yml`'s Windows leg and update this page.
