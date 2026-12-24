-- v30 schema: what a sync remembers about each account's pull requests. See
-- issues #481, #483, #484 and #487, and
-- docs/adr/0035-sync-changed-pull-requests-individually.md.
--
-- - `detail_updated_at` is GitHub's `updatedAt` of the version that was last
--   fetched and stored completely for the account. NULL means it has to be
--   fetched, which is where every existing row starts.
-- - `detail_failed_at` is when that last failed, or NULL if it has worked since.
--   Those wait until the other pull requests have been fetched.
-- - `gone_at` is when the pull request stopped concerning the account, or NULL
--   while it does. The row stays for a while, because it knows what the user has
--   read and archived, and the pull request can come back.
--
-- The responses the sync used to keep in `etags` are what lost changes, and
-- nothing reads them any more. That goes for the hash of each response as well.
-- Settings' list of repositories is fetched again the next time it's opened.
--
-- Migrations are forward-only and never edited in place. Add new migrations
-- as `NNNN_description.sql` rather than amending this file.

ALTER TABLE pull_request_viewer_relations ADD COLUMN detail_updated_at INTEGER;
ALTER TABLE pull_request_viewer_relations ADD COLUMN detail_failed_at  INTEGER;
ALTER TABLE pull_request_viewer_relations ADD COLUMN gone_at           INTEGER;

DELETE FROM etags;
ALTER TABLE etags DROP COLUMN body_sha256;
