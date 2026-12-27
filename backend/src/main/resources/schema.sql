CREATE TABLE IF NOT EXISTS diary_entry (
                                           entry_date TEXT PRIMARY KEY NOT NULL,
                                           body       TEXT NOT NULL,
                                           created_at TEXT NOT NULL,
                                           updated_at TEXT NOT NULL
);