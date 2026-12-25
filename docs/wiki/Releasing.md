# Releasing

How a PRism release gets cut. The first release is 2.0.0: run `prepare-release.yml` with `version` set to `2.0.0`.

## One-time setup (before the first release)

These steps happen once per repository. Do them before cutting the first release.

### 1. Generate the Tauri updater keypair

The updater key signs every installer so the auto-update plugin can verify downloads. It is separate from OS code signing, which PRism doesn't use.

```bash
pnpm tauri signer generate -w ~/.tauri/prism-updater.key
```

Capture both halves:

- **Private key** -> GitHub repository secret `TAURI_SIGNING_PRIVATE_KEY`.
- **Password** -> GitHub repository secret `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
- **Public key** -> commit into `src-tauri/tauri.conf.json` under `plugins.updater.pubkey`, replacing the `"REPLACE_WITH_GENERATED_PUBLIC_KEY"` placeholder. Open a small PR for this; a Conventional Commit title such as `chore(tauri): updater pubkey` fits.

Keep the local copy of the private key safe. Losing it means cutting a new keypair, which invalidates auto-update for anyone already on the old key; they'll need to reinstall from a fresh download. Rotating it means running `pnpm tauri signer generate` again, updating both secrets, and shipping a release whose `pubkey` matches the new private key.

### 2. Configure GitHub Pages

The updater manifest (`latest.json`) ships from the `gh-pages` branch via `.github/workflows/update-manifest.yml`.

- Repo Settings -> Pages -> **Source: Deploy from a branch**, **Branch: `gh-pages`**, **Root (`/`)**.

The workflow creates the `gh-pages` branch on its first run. If the branch doesn't exist yet, run the workflow once after the first release, set Pages to serve it, and confirm <https://cerinoligutom.github.io/PRism/latest.json> is reachable before announcing the release. That URL is the updater's endpoint in `src-tauri/tauri.conf.json`.

### 3. Confirm the required secrets

Repo Settings -> Secrets and variables -> Actions. Confirm:

- `TAURI_SIGNING_PRIVATE_KEY`
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`

No other secrets are needed for the release build. The installers are unsigned at the OS level on macOS and Windows.

### 4. Register the OAuth app

People sign in to GitHub through an OAuth app that belongs to the project. The official one is registered to `cerinoligutom` and its client ID is in the code, so follow these steps only for a fork, or to replace the app if it's ever deleted:

1. Open <https://github.com/settings/applications/new>.
2. Fill in **Application name** with `PRism`, which people see when they approve it, and **Homepage URL** with the repository's address.
3. Repeat the homepage URL under **Redirect URI**. PRism doesn't use it, but GitHub won't save the app without one.
4. Tick **Enable Device Flow**, leave **Expire user access tokens** ticked, and register the app.
5. Copy the **Client ID** into `CLIENT_ID` in `src-tauri/crates/core/src/auth/oauth.rs` and commit it. It's public, and PRism doesn't need a client secret.

Keep the app once people are using it. Deleting it signs everyone out, and a new client ID needs a new release.

## Cutting a release

### 1. Platform-QA on the current `main`

Walk [Platform-QA](Platform-QA) on macOS, Windows, and Linux before tagging.

### 2. Trigger `prepare-release.yml`

GitHub Actions UI -> `Prepare release` workflow -> **Run workflow**:

- `bump`: `patch`, `minor` or `major`. Ignored when `version` is set.
- `version`: override `X.Y.Z` without a leading `v`. For the first release, set `2.0.0`.
- `dry_run`: preview the composed notes in the workflow summary without opening a PR.

The workflow runs `pnpm bump-version` to sync `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and the `prism` and `prism-core` entries in `src-tauri/Cargo.lock`. It then runs `pnpm stamp-changelog` to promote `[Unreleased]` to `[vX.Y.Z] - YYYY-MM-DD`, with a fresh empty `[Unreleased]` above. If the version files already have the target version, `bump-version` changes nothing; the changelog still changes, so the PR still has a commit.

The workflow opens a PR titled `chore(release): vX.Y.Z` on `release/vX.Y.Z` with:

- The version files and `src-tauri/Cargo.lock` bumped when they don't already have the version, and `CHANGELOG.md` promoted.
- The PR body holding the composed notes from squashed PR titles since the last `v*` tag, grouped by Conventional Commit type: Breaking, Added, Fixed, Changed, Documentation and Misc.

It refuses to run if the `vX.Y.Z` tag or the `release/vX.Y.Z` branch already exists.

### 3. Review the release PR

Check:

- The correct version in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.lock` (run `pnpm check-version`).
- The changelog reads as you want users to see it. Edit the file directly in the PR if needed; the workflow only seeded the first draft.
- No surprises in the diff.

Squash-merge to `main`. Then `tag-on-release-merge.yml` runs on the push:

- It matches when the head commit's subject is `chore(release): vX.Y.Z` (optionally with GitHub's `(#NNN)` squash-merge suffix), `CHANGELOG.md` changed, and the version in `package.json` is that `X.Y.Z`.
- It pushes an annotated `vX.Y.Z` tag at the merge commit. If the tag already exists, the run fails.
- If the subject and `CHANGELOG.md` match but `package.json` has a different version, the run fails with an error naming both versions. Fix the version in the release PR before merging.

### 4. Wait for `release.yml` to produce the draft release

The tag push triggers `release.yml`, which builds a four-platform matrix:

- `macos-latest`, twice: once for Intel and once for Apple Silicon -> `.dmg` + `.app`.
- `windows-latest` -> `.msi`.
- `ubuntu-24.04` -> `.AppImage` + `.deb`.

All artefacts are signed by the Tauri updater key and uploaded to a **draft** GitHub Release at the new tag. Wait for the workflow to complete.

### 5. Review the draft release

Open the draft in the GitHub UI and:

- Confirm each platform's artefacts are present and named correctly.
- Open a `.dmg`. The window has PRism's picture, with the app on the left and Applications on the right. If it opens as a plain folder, Finder's part was left out: check `TAURI_BUNDLER_DMG_IGNORE_CI` in `release.yml`.
- Download at least one artefact per platform and smoke-test that it launches. The [README](https://github.com/cerinoligutom/PRism#install) says how to get past the warnings on macOS and Windows.
- Edit the release notes body if the composed text needs polish.

### 6. Click Publish

Publishing the draft fires the `release: published` event, which triggers `update-manifest.yml`. That workflow:

- Downloads the `.sig` files from the release and copies the signatures into the manifest verbatim. It signs nothing of its own and needs no new secrets.
- Composes `latest.json` with `version`, `pub_date`, and `platforms.{darwin-aarch64, darwin-x86_64, windows-x86_64, linux-x86_64}` entries pointing at the release asset URLs.
- Pushes the manifest to the `gh-pages` branch root.

Once that workflow finishes, `https://cerinoligutom.github.io/PRism/latest.json` reflects the new release. Users who turn on **Check for updates automatically** in **Settings -> About and updates** pick it up shortly after start and every 6 hours. Nothing is installed until they choose **Install and restart**.

## Smoke-testing the updater end-to-end

Once a real release has shipped, verify the update path works:

1. Install the published binary on a fresh machine (or move the local app data folder aside).
2. Open PRism, sign in, then go to **Settings -> About and updates** and turn **Check for updates automatically** on.
3. Cut a small follow-up release (for example `vX.Y.(Z+1)` with a one-line CHANGELOG entry).
4. Choose **Check now** in **Settings -> About and updates**. The update callout appears with "PRism X.Y.Z is available. Installing it restarts PRism."
5. Choose **Install and restart**. PRism restarts into the new version. The About section shows the new version and the build it was made from.

If the check fails, the panel shows the reason. The most likely causes are a signature mismatch (a rotated keypair without rebuilding) or a manifest 404 (Pages not pointing at `gh-pages` yet).

## When things go wrong

### A platform leg failed in `release.yml`

The matrix uses `fail-fast: false`, so the other platforms still upload. Investigate the failed job, push a fix to `main`, then either:

- **Re-run the failed leg only**: Actions UI -> the failed workflow run -> "Re-run failed jobs". The fix needs to be a no-op for the already-uploaded artefacts (for example the failed leg's local toolchain issue, not a code bug).
- **Delete the draft and re-tag**: `gh release delete vX.Y.Z`, then `git tag -d vX.Y.Z && git push origin :refs/tags/vX.Y.Z`, then trigger `prepare-release.yml` again. Cleaner when the failure was a real code bug that needed a follow-up commit.

### Manifest workflow failed after publish

`update-manifest.yml` runs after Publish. If it fails (most commonly a missing `.sig` file because `bundle.createUpdaterArtifacts: true` was accidentally removed from `tauri.conf.json`), the published release is fine but the updater manifest is stale. Fix the underlying issue, then re-run the workflow: Actions UI -> `Update manifest` -> the failed run -> "Re-run all jobs".

### Need to pull a release

`gh release delete vX.Y.Z --cleanup-tag` removes both the release and the tag. Users already on that version stay on it (the updater won't downgrade them); the manifest at `gh-pages` continues serving whatever was last published.

## Outstanding follow-ups

Tracked separately, not blocking version 2:

- **gitleaks CI flake**: `gitleaks-action@v3` intermittently fails its license validation step on PRs (HTTP 401 on the user-lookup call). Either apply for the free OSS licence at <https://gitleaks.io>, pin the action to a pre-license version, or replace the action wrapper with the `gitleaks` binary directly in a workflow step.
- **SignPath OSS application**: would remove the Windows SmartScreen warning each release. Apply at <https://signpath.org/products/foundation>; once approved, add a sign step to `release.yml`'s Windows leg and update this page.
- **macOS code signing**: if the project's funding situation shifts, an Apple Developer ID and notarisation removes the Gatekeeper click-through. Costs $99/yr and is fully additive to the current pipeline.
