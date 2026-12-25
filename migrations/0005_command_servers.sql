CREATE TABLE IF NOT EXISTS command_servers (
    command_id TEXT NOT NULL,
    server_id TEXT NOT NULL,
    PRIMARY KEY (command_id, server_id),
    FOREIGN KEY (command_id) REFERENCES commands(id) ON DELETE CASCADE,
    FOREIGN KEY (server_id) REFERENCES servers(id) ON DELETE CASCADE
);

INSERT OR IGNORE INTO command_servers (command_id, server_id)
SELECT id, server_id
FROM commands
WHERE server_id IS NOT NULL;
