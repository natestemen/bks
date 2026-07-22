CREATE TABLE loan_requests (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    book_id INTEGER NOT NULL REFERENCES books(id),
    requester_name TEXT NOT NULL,
    requester_contact TEXT NOT NULL,
    message TEXT,
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'denied', 'cancelled')),
    requested_at TEXT NOT NULL DEFAULT (datetime('now')),
    decided_at TEXT
);

CREATE INDEX idx_loan_requests_book_id ON loan_requests(book_id);
CREATE INDEX idx_loan_requests_status ON loan_requests(status);
