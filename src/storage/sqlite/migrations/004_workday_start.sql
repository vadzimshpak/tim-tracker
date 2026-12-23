-- NULL keeps historical workdays on the legacy restore path.
ALTER TABLE workdays ADD COLUMN starts_at TEXT;
