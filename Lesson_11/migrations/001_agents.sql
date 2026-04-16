CREATE TABLE IF NOT EXISTS agents (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    model TEXT NOT NULL,
    framework TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

INSERT INTO agents (name, model, framework) VALUES
    ('Claude', 'claude-opus-4-20250514', 'Claude Code'),
    ('Codex', 'gpt-4.1', 'Codex CLI'),
    ('Gemini', 'gemini-2.5-pro', 'Gemini CLI'),
    ('Devin', 'custom', 'Devin'),
    ('Copilot', 'gpt-4.1', 'GitHub Copilot');
