# Spec-Driven Development with Sphinx-Needs

A hands-on course teaching spec-driven development through building **AgentClinic** — a whimsical AI agent health clinic — in Rust, with formally traceable specifications using [sphinx-needs](https://sphinx-needs.readthedocs.io/).

## What You'll Learn

- Write traceable specifications using sphinx-needs directives (requirements, specs, tests, decisions)
- Apply a repeatable plan-implement-verify workflow with formal traceability
- Validate specs with JSON Schema (local + network rules) and `ubc check`
- Use pharaoh AI skills for gap analysis, impact analysis, and traceability queries

## Course Structure

Each `Lesson_NN/` folder is a self-contained snapshot of the project at the start of that lesson. Copy whichever folder you want and begin from there.

| Lesson | Title | Topics |
|--------|-------|--------|
| 00 | Sphinx & RST Foundation | RST basics, sphinx-needs setup, first directive |
| 01 | Environment Setup | Rust/Actix scaffold, dual workflow (app + specs) |
| 02 | Creating the Constitution | Mission, decisions, roadmap as need objects |
| 03 | Feature Specification | Requirements, specs, tests with traceability links |
| 04 | Feature Implementation | Implement against specs, impl directives |
| 05 | Feature Validation | Traceability matrices, status updates, spec drift |
| 06 | Project Replanning | Risks, needflow diagrams, testing framework |
| 07 | The Second Feature Phase | Full cycle, needpie charts, complex need graphs |
| 08 | The MVP | Full app, coverage reports, needs.json export |
| 09 | Legacy Support | Reverse-engineer specs from existing code |
| 10 | Build Your Own Workflow | Skills, CI pipeline, pre-commit hooks |
| 11 | Pharaoh & Capstone | AI-powered spec analysis and gap detection |

## Quick Start

```bash
# Pick a lesson (e.g., Lesson_02)
cp -r Lesson_02/ my-agentclinic/
cd my-agentclinic

# Build the specs
cd docs && sphinx-build -b html . _build/html && cd ..

# Build the app (Lesson_01+)
cargo build
cargo run
```

## Prerequisites

- Python 3.10+ with pip
- Rust (via rustup)
- A coding agent (Claude Code, Codex CLI, Gemini CLI, etc.)
- An IDE (VS Code with ubcode extension recommended)

## Tech Stack

**Specs:** Sphinx, sphinx-needs, ubproject.toml, schemas.json, ubcode/ubc
**App:** Rust, Actix-web, Askama, PicoCSS, SQLite (rusqlite)
**Capstone:** Pharaoh agentic skills
