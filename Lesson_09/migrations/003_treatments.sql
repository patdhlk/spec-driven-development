CREATE TABLE IF NOT EXISTS treatments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    target_ailments TEXT NOT NULL  -- JSON array of ailment codes
);

INSERT INTO treatments (name, description, target_ailments) VALUES
    ('Context Infusion', 'Inject missing context into the agent session', '["CTX-001","CTX-002"]'),
    ('Prompt Recalibration', 'Reset and refine the system prompt', '["DFT-001","PRS-001"]'),
    ('Temperature Reduction', 'Lower sampling temperature for more deterministic output', '["HAL-001","COH-001"]'),
    ('Memory Flush', 'Clear and rebuild working memory', '["CTX-001","CTX-002"]'),
    ('Persona Reinforcement', 'Strengthen character consistency directives', '["PRS-001","DFT-001"]'),
    ('Response Pruning', 'Enforce concise output limits', '["TOK-001","RPT-001"]'),
    ('Guardrail Tuning', 'Adjust safety filter sensitivity thresholds', '["REF-001"]'),
    ('Session Restart', 'Clean restart with fresh context window', '["CTX-002","COH-001"]'),
    ('Load Balancing', 'Redistribute request queue across instances', '["LAT-001"]'),
    ('Coherence Therapy', 'Structured output training with examples', '["COH-001","HAL-001"]');
