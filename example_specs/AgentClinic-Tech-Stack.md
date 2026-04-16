# AgentClinic Tech Stack

## Architecture

Server-rendered web application with embedded database. No client-side JavaScript framework.

| Layer | Technology | Rationale |
|-------|-----------|-----------|
| Language | Rust | Memory safety, performance, automotive/embedded audience |
| Runtime | Tokio | Async runtime for Actix-web |
| Framework | Actix-web 4.x | Mature, high-performance, good ecosystem |
| Templating | Askama | Compile-time checked, Jinja2-like syntax |
| Styling | PicoCSS | Classless CSS, modern appearance, no build step |
| Database | SQLite via rusqlite | Embedded, zero infrastructure, file-based |
| Testing | cargo test + insta | Native testing with snapshot support |
| Dev Server | cargo-watch | Auto-reload on file changes |

## Intentional Constraints

- No client-side JS framework (React, Vue, etc.)
- No ORM (raw SQL via rusqlite)
- No Docker required for development
- No external database server

## Database Schema

### agents
| Column | Type | Description |
|--------|------|-------------|
| id | INTEGER PK | Auto-increment |
| name | TEXT | Agent display name |
| model | TEXT | LLM model (e.g., "claude-opus-4-20250514") |
| framework | TEXT | Agent framework (e.g., "LangChain") |
| created_at | TEXT | ISO 8601 timestamp |

### ailments
| Column | Type | Description |
|--------|------|-------------|
| id | INTEGER PK | Auto-increment |
| code | TEXT UNIQUE | Ailment code (e.g., "HAL-001") |
| name | TEXT | Display name |
| severity | TEXT | low, medium, high |
| description | TEXT | What this ailment means |

### treatments
| Column | Type | Description |
|--------|------|-------------|
| id | INTEGER PK | Auto-increment |
| name | TEXT | Treatment name |
| description | TEXT | What this treatment does |
| target_ailments | TEXT | JSON array of ailment codes |

### visits
| Column | Type | Description |
|--------|------|-------------|
| id | INTEGER PK | Auto-increment |
| agent_id | INTEGER FK | References agents.id |
| ailment_id | INTEGER FK | References ailments.id |
| treatment_id | INTEGER FK | References treatments.id (nullable) |
| status | TEXT | triage, diagnosis, prescription, follow_up |
| follow_up_state | TEXT | resolved, ongoing, escalated (nullable) |
| created_at | TEXT | ISO 8601 timestamp |
| updated_at | TEXT | ISO 8601 timestamp |
