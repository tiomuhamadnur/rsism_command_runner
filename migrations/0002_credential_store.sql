CREATE TABLE IF NOT EXISTS credential_meta (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    verifier_salt BLOB NOT NULL,
    verifier_nonce BLOB NOT NULL,
    verifier_ciphertext BLOB NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
