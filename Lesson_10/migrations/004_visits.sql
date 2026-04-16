CREATE TABLE IF NOT EXISTS visits (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    agent_id INTEGER NOT NULL REFERENCES agents(id),
    ailment_id INTEGER NOT NULL REFERENCES ailments(id),
    treatment_id INTEGER REFERENCES treatments(id),
    status TEXT NOT NULL DEFAULT 'triage'
        CHECK (status IN ('triage', 'diagnosis', 'prescription', 'follow_up')),
    follow_up_state TEXT
        CHECK (follow_up_state IN ('resolved', 'ongoing', 'escalated')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Seed visits
INSERT INTO visits (agent_id, ailment_id, treatment_id, status, follow_up_state) VALUES
    (1, 1, 3, 'follow_up', 'resolved'),
    (1, 6, 6, 'follow_up', 'ongoing'),
    (2, 3, 8, 'prescription', NULL),
    (3, 2, 1, 'follow_up', 'resolved'),
    (4, 4, 2, 'diagnosis', NULL),
    (5, 10, 10, 'triage', NULL);
