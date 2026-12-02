CREATE INDEX idx_assignees_active_created_id
    ON assignees (created_at, id) WHERE deleted_at IS NULL;
CREATE INDEX idx_todos_undeleted_archived_id
    ON todos (archived_at DESC, id DESC) WHERE deleted_at IS NULL;
DROP INDEX idx_todos_undeleted_archived_at;
