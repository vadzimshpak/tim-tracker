-- Existing archived tasks have no known completion date.
ALTER TABLE tasks ADD COLUMN completed_at TEXT;
ALTER TABLE tasks ADD COLUMN completed_day TEXT CHECK (
    (completed_at IS NULL AND completed_day IS NULL)
    OR (completed = 1 AND completed_at IS NOT NULL AND completed_day IS NOT NULL)
);
CREATE INDEX tasks_completed_day ON tasks(completed_day) WHERE completed_day IS NOT NULL;
