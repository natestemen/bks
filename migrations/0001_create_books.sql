CREATE TABLE books (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    isbn TEXT UNIQUE,
    title TEXT NOT NULL,
    authors TEXT NOT NULL,
    cover_image_url TEXT,
    publisher TEXT,
    description TEXT,
    page_count INTEGER,
    published_year INTEGER,
    condition_notes TEXT,
    location_notes TEXT,
    added_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
