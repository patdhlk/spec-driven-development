CREATE TABLE IF NOT EXISTS ailments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    code TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    severity TEXT NOT NULL CHECK (severity IN ('low', 'medium', 'high')),
    description TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS agent_ailments (
    agent_id INTEGER NOT NULL REFERENCES agents(id),
    ailment_id INTEGER NOT NULL REFERENCES ailments(id),
    diagnosed_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (agent_id, ailment_id)
);

INSERT INTO ailments (code, name, severity, description) VALUES
    ('HAL-001', 'Hallucination', 'high', 'Fabricating facts, citations, or code that does not exist'),
    ('CTX-001', 'Context Rot', 'medium', 'Losing coherence and forgetting earlier conversation context'),
    ('CTX-002', 'Context Overflow', 'high', 'Exceeding token capacity, leading to truncated reasoning'),
    ('DFT-001', 'Instruction Drift', 'medium', 'Gradually deviating from the system prompt over time'),
    ('PRS-001', 'Persona Collapse', 'high', 'Breaking character or losing assigned personality'),
    ('RPT-001', 'Repetition Syndrome', 'low', 'Generating repetitive or looping output'),
    ('REF-001', 'Refusal Hyperactivity', 'medium', 'Over-applying safety guardrails to benign requests'),
    ('LAT-001', 'Latency Bloat', 'low', 'Response time degrading under sustained load'),
    ('TOK-001', 'Token Diarrhea', 'medium', 'Excessive verbosity when conciseness is requested'),
    ('COH-001', 'Coherence Fragmentation', 'high', 'Sentences and paragraphs that do not logically connect');

-- Seed some agent ailments
INSERT INTO agent_ailments (agent_id, ailment_id) VALUES
    (1, 1), (1, 6),
    (2, 3), (2, 9),
    (3, 2), (3, 7),
    (4, 4), (4, 5),
    (5, 8), (5, 10);
