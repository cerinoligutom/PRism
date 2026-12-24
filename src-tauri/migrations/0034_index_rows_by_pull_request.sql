-- v34 schema: find the rows that belong to a pull request without reading the
-- whole table. See issue #489 and
-- docs/adr/0036-list-tracked-repositories-with-graphql.md.
--
-- Deleting a pull request looks for them in every table that refers to it. When
-- the user stops tracking a busy repository, hundreds are deleted at once, and
-- nothing else can use the database in the meantime.
--
-- Migrations are forward-only and never edited in place. Add new migrations
-- as `NNNN_description.sql` rather than amending this file.

CREATE INDEX idx_timeline_events_pr
    ON timeline_events (pull_request_id, created_at);

CREATE INDEX idx_pull_request_viewer_relations_pr
    ON pull_request_viewer_relations (pull_request_id);
