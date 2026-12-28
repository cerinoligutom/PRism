<!--
PR title must be a Conventional Commit, e.g.:
  feat(ui): save a search as a view
  fix(sync): keep an unreadable pull request from stopping the rest
  docs(wiki): describe how a sync finds changes

It becomes the squash commit message on `main`.
-->

## Summary

<!-- 1-3 sentences. What changed and why. -->

## Linked issues

Closes #
<!-- Use additional `Refs #N` lines for related issues. -->

## Type of change

<!-- Tick all that apply. Must match the prefix in the PR title. -->

- [ ] `feat` - new user-visible functionality
- [ ] `fix` - bug fix
- [ ] `docs` - documentation only
- [ ] `style` - whitespace / formatting only
- [ ] `refactor` - no behaviour change
- [ ] `perf` - performance improvement
- [ ] `test` - tests only
- [ ] `build` - build system, packaging, dependencies
- [ ] `ci` - CI configuration
- [ ] `chore` - repo plumbing / housekeeping
- [ ] `revert` - reverts a prior commit (reference SHA in body)
- [ ] Breaking change (add `!` to type and a `BREAKING CHANGE:` footer)

## Test plan

<!--
Required. Steps the reviewer can run to verify. Don't write "tests pass": describe
WHAT you verified and HOW. Be specific about the golden path and any edge cases.
-->

## Screenshots / recordings

<!-- For UI changes. Delete this section if N/A. -->

## Checklist

- [ ] PR title is a Conventional Commit and matches the type ticked above
- [ ] At least one linked issue (`Closes #N` or `Refs #N`)
- [ ] Code builds and type-checks locally
- [ ] Rust formatting and clippy pass
- [ ] New tests added where appropriate; all tests pass
- [ ] No secrets, no debug statements, no placeholder code
- [ ] The guide (`src/lib/guide.ts`) still explains what's on screen: every icon, label, colour, count, section and stat this PR adds, removes or alters
- [ ] The website's docs (`website/docs/`) still say how to use PRism: everything this PR changes that people notice, such as a setting, a notification, a filter, a step or a default
- [ ] Other documentation updated (README / CONTRIBUTING / wiki source / code comments)
- [ ] Wiki source in `docs/wiki/` updated and the PR description notes if a mirror push is needed
- [ ] Self-review pass completed before requesting review
