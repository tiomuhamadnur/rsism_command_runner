CREATE TABLE commands_new (
    id TEXT PRIMARY KEY,
    server_id TEXT,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    command_text TEXT NOT NULL,
    timeout_seconds INTEGER NOT NULL DEFAULT 60,
    sort_order INTEGER NOT NULL DEFAULT 0,
    enabled INTEGER NOT NULL DEFAULT 1,
    category_id TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (server_id) REFERENCES servers(id) ON DELETE CASCADE,
    FOREIGN KEY (category_id) REFERENCES categories(id) ON DELETE SET NULL
);

INSERT INTO commands_new (
    id, server_id, name, description, command_text, timeout_seconds,
    sort_order, enabled, category_id, created_at, updated_at
)
SELECT
    id, server_id, name, description, command_text, timeout_seconds,
    sort_order, enabled, category_id, created_at, updated_at
FROM commands;

DROP TABLE commands;
ALTER TABLE commands_new RENAME TO commands;
CREATE INDEX IF NOT EXISTS idx_commands_server_id ON commands(server_id);

ALTER TABLE executions ADD COLUMN batch_id TEXT;
CREATE INDEX IF NOT EXISTS idx_executions_batch_id ON executions(batch_id);
