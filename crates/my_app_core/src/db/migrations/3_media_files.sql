CREATE TABLE media_files (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    media_id   INTEGER NOT NULL REFERENCES media_items (id) ON DELETE CASCADE,
    episode_id INTEGER REFERENCES episodes (id) ON DELETE CASCADE, -- NULL for movies
    file_path  TEXT NOT NULL,
    codec      TEXT,                                            -- e.g., 'raw', 'h264', 'hevc'
    size_bytes BIGINT,
    is_active  BOOLEAN DEFAULT TRUE
);