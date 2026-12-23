-- v29 schema: GitHub's own id for a repository. See issue #480 and
-- docs/adr/0035-sync-changed-pull-requests-individually.md.
--
-- Settings stored a repository under a local id and discovery stored it under
-- GitHub's, so a repository that went through both broke every sync. `id` is
-- now always local, and a repository is recognised by `github_id`. Existing
-- rows get theirs the next time GitHub returns the repository.
--
-- Migrations are forward-only and never edited in place. Add new migrations
-- as `NNNN_description.sql` rather than amending this file.

ALTER TABLE repos ADD COLUMN github_id INTEGER;

CREATE UNIQUE INDEX idx_repos_account_github_id
    ON repos (account_id, github_id)
    WHERE github_id IS NOT NULL;
