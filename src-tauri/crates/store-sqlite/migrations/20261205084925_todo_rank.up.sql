ALTER TABLE todos RENAME TO todos_unranked;

CREATE TABLE todos (
    id TEXT NOT NULL PRIMARY KEY,
    title TEXT NOT NULL CHECK (
        length(trim(title)) BETWEEN 1 AND 100 AND instr(title, char(0)) = 0
    ),
    description TEXT CHECK (
        length(description) <= 2000 AND instr(description, char(0)) = 0
    ),
    assignee_id TEXT REFERENCES assignees (id),
    due_at BLOB CHECK (length(due_at) = 16),
    created_at BLOB NOT NULL CHECK (length(created_at) = 16),
    started_at BLOB CHECK (length(started_at) = 16),
    completed_at BLOB CHECK (length(completed_at) = 16),
    archived_at BLOB CHECK (length(archived_at) = 16),
    deleted_at BLOB CHECK (length(deleted_at) = 16),
    rank TEXT COLLATE BINARY NOT NULL UNIQUE,
    CHECK (completed_at IS NULL OR started_at IS NOT NULL)
) STRICT;

-- Strip one base-62 digit per step. Subtracting one from the quotient
-- starts the next integer width at zero (az -> b00, bzz -> c000).
WITH RECURSIVE digits(id, remaining, suffix) AS (
    SELECT id, row_number() OVER (ORDER BY created_at, id) - 1, ''
    FROM todos_unranked
    UNION ALL
    SELECT id, remaining / 62 - 1,
           substr('0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz',
                  remaining % 62 + 1, 1) || suffix
    FROM digits WHERE remaining >= 0
)
INSERT INTO todos (
    id, title, description, assignee_id, due_at,
    created_at, started_at, completed_at, archived_at, deleted_at, rank
)
SELECT t.id, t.title, t.description, t.assignee_id, t.due_at,
       t.created_at, t.started_at, t.completed_at, t.archived_at, t.deleted_at,
       char(unicode('a') + length(d.suffix) - 1) || d.suffix
FROM digits AS d JOIN todos_unranked AS t ON t.id = d.id
WHERE d.remaining < 0;

DROP TABLE todos_unranked;
CREATE INDEX idx_todos_assignee_id_deleted_at ON todos (assignee_id, deleted_at);
CREATE INDEX idx_todos_undeleted_archived_id
    ON todos (archived_at DESC, id DESC) WHERE deleted_at IS NULL;
