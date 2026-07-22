CREATE TABLE loans (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    book_id INTEGER NOT NULL REFERENCES books(id),
    source_request_id INTEGER REFERENCES loan_requests(id),
    borrower_name TEXT NOT NULL,
    borrower_contact TEXT NOT NULL,
    loaned_at TEXT NOT NULL DEFAULT (datetime('now')),
    due_at TEXT,
    returned_at TEXT,
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'returned'))
);

CREATE INDEX idx_loans_book_id ON loans(book_id);
CREATE INDEX idx_loans_active_book ON loans(book_id) WHERE returned_at IS NULL;
