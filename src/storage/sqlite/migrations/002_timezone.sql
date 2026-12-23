CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT;

ALTER TABLE workdays ADD COLUMN timezone TEXT;
ALTER TABLE workdays ADD COLUMN starts_at TEXT;
