-- v30 schema: which version of a pull request each account has. See issues
-- #481, #484 and #487, and docs/adr/0035-sync-changed-pull-requests-individually.md.
--
-- `detail_updated_at` is GitHub's `updatedAt` of the version that was last
-- fetched and stored completely for the account. NULL means it has to be
-- fetched, which is where every existing row starts.
--
-- The responses the sync used to keep in `etags` are what lost changes, and
-- nothing reads them any more. Settings' list of repositories is fetched again
-- the next time it's opened.
--
-- Migrations are forward-only and never edited in place. Add new migrations
-- as `NNNN_description.sql` rather than amending this file.

ALTER TABLE pull_request_viewer_relations ADD COLUMN detail_updated_at INTEGER;

DELETE FROM etags;
