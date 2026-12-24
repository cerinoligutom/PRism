-- v33 schema: which requested changes the user has seen. See issue #494 and
-- docs/adr/0035-sync-changed-pull-requests-individually.md.
--
-- Requested changes counted as seen if they were submitted before the user last
-- opened the pull request, even if no sync had brought them yet.
--
-- `changes_requested_seen_at` is when the newest of the ones that PRism had was
-- submitted. Nobody knows that for the pull requests opened so far, so it starts
-- with the time they were opened, which is what counted until now.
--
-- Migrations are forward-only and never edited in place. Add new migrations
-- as `NNNN_description.sql` rather than amending this file.

ALTER TABLE pull_request_viewer_relations ADD COLUMN changes_requested_seen_at INTEGER;

UPDATE pull_request_viewer_relations SET changes_requested_seen_at = read_at;
