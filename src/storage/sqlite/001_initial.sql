CREATE TABLE workspaces (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    rate TEXT NOT NULL,
    currency TEXT NOT NULL
) STRICT;

CREATE TABLE projects (
    id INTEGER PRIMARY KEY,
    workspace_id INTEGER NOT NULL REFERENCES workspaces(id),
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    rate TEXT,
    currency TEXT,
    CHECK ((rate IS NULL) = (currency IS NULL))
) STRICT;
CREATE INDEX projects_workspace ON projects(workspace_id);

CREATE TABLE tasks (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects(id),
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    description TEXT NOT NULL DEFAULT '',
    completed INTEGER NOT NULL DEFAULT 0 CHECK (completed IN (0, 1)),
    rate TEXT,
    currency TEXT,
    CHECK ((rate IS NULL) = (currency IS NULL))
) STRICT;
CREATE INDEX tasks_project ON tasks(project_id);

-- Store the local calendar day separately from the precise UTC timestamps.
CREATE TABLE workdays (day TEXT PRIMARY KEY) STRICT;
CREATE TABLE periods (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    day TEXT NOT NULL REFERENCES workdays(day),
    task_id INTEGER REFERENCES tasks(id),
    rate TEXT,
    currency TEXT,
    started TEXT NOT NULL,
    ended TEXT,
    confirmed TEXT NOT NULL,
    CHECK ((task_id IS NULL) = (rate IS NULL)),
    CHECK ((rate IS NULL) = (currency IS NULL)),
    CHECK (confirmed >= started),
    CHECK (ended IS NULL OR (ended > started AND ended = confirmed))
) STRICT;
CREATE UNIQUE INDEX one_active ON periods((1)) WHERE ended IS NULL;
CREATE UNIQUE INDEX day_start ON periods(day, started);
CREATE INDEX task_periods ON periods(task_id, day);
