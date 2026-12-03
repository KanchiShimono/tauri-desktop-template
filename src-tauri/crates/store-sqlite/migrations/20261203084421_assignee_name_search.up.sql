ALTER TABLE assignees ADD COLUMN name_search_key TEXT;
CREATE INDEX idx_assignees_missing_name_search_key
    ON assignees (id) WHERE name_search_key IS NULL;
