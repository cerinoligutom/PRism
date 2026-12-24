-- v31 schema: a deleted pull request takes its notifications off the unread
-- count. See issue #481 and
-- docs/adr/0035-sync-changed-pull-requests-individually.md.
--
-- A notification is unread for as long as what it's about needs the user, and
-- once its pull request is gone, for as long as `read_at` is NULL (ADR 0031).
-- Nothing sets `read_at` before that, so deleting a pull request would bring
-- back everything the user has already dealt with.
--
-- Migrations are forward-only and never edited in place. Add new migrations
-- as `NNNN_description.sql` rather than amending this file.

CREATE TRIGGER trg_pull_requests_delete_marks_notifications_read
BEFORE DELETE ON pull_requests
BEGIN
    UPDATE notifications
       SET read_at = unixepoch()
     WHERE pull_request_id = OLD.id
       AND read_at IS NULL;
END;
