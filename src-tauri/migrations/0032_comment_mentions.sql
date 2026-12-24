-- v32 schema: who a comment mentions. See issue #486 and
-- docs/adr/0035-sync-changed-pull-requests-individually.md.
--
-- `mentions_viewer` said that a comment mentions "the viewer", but accounts can
-- share a pull request and it didn't say which one. A scan set it for comments
-- dated after the previous scan, so it missed the ones that were posted while a
-- sync was running.
--
-- `mentions` holds the logins themselves, written together with the comment:
-- lower case with a space around each, or empty. Until GitHub returns a comment
-- again, it mentions the account that the scan ran for.
--
-- Migrations are forward-only and never edited in place. Add new migrations
-- as `NNNN_description.sql` rather than amending this file.

ALTER TABLE review_comments ADD COLUMN mentions TEXT NOT NULL DEFAULT '';
ALTER TABLE issue_comments  ADD COLUMN mentions TEXT NOT NULL DEFAULT '';
ALTER TABLE reviews         ADD COLUMN mentions TEXT NOT NULL DEFAULT '';

UPDATE review_comments
   SET mentions = ' ' || lower(viewer.login) || ' '
  FROM review_threads t
  JOIN pull_requests pr ON pr.id = t.pull_request_id
  JOIN repos r ON r.id = pr.repo_id
  JOIN accounts viewer ON viewer.id = r.account_id
 WHERE t.id = review_comments.review_thread_id
   AND review_comments.mentions_viewer = 1;

UPDATE issue_comments
   SET mentions = ' ' || lower(viewer.login) || ' '
  FROM pull_requests pr
  JOIN repos r ON r.id = pr.repo_id
  JOIN accounts viewer ON viewer.id = r.account_id
 WHERE pr.id = issue_comments.pull_request_id
   AND issue_comments.mentions_viewer = 1;

UPDATE reviews
   SET mentions = ' ' || lower(viewer.login) || ' '
  FROM pull_requests pr
  JOIN repos r ON r.id = pr.repo_id
  JOIN accounts viewer ON viewer.id = r.account_id
 WHERE pr.id = reviews.pull_request_id
   AND reviews.mentions_viewer = 1;

ALTER TABLE review_comments DROP COLUMN mentions_viewer;
ALTER TABLE issue_comments  DROP COLUMN mentions_viewer;
ALTER TABLE reviews         DROP COLUMN mentions_viewer;
ALTER TABLE pull_request_viewer_relations DROP COLUMN mention_scan_watermark_at;
