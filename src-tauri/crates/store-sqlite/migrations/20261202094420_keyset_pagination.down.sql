CREATE INDEX idx_todos_undeleted_archived_at
    ON todos (archived_at) WHERE deleted_at IS NULL;
DROP INDEX idx_todos_undeleted_archived_id;
DROP INDEX idx_assignees_active_created_id;
