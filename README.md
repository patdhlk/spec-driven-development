# Spec-Driven Development with Sphinx-Needs

A 12-lesson course teaching spec-driven development through building **AgentClinic** — a whimsical AI agent health clinic — in Rust, with formally traceable specifications using [sphinx-needs](https://sphinx-needs.readthedocs.io/).

This course mirrors the structure of the [DeepLearning.AI / JetBrains spec-driven development course](https://www.deeplearning.ai/) by Paul Everitt, but replaces plain markdown specs with sphinx-needs RST documents and the TypeScript/Hono stack with Rust/Actix-web.

## Why This Course?

The original course teaches spec-driven development with markdown files. This version elevates the concept:

- **Traceable specs** — Every requirement, specification, and test case gets a unique ID with typed relationships
- **Schema validation** — JSON Schema rules catch malformed specs before they reach code
- **Automotive-friendly** — Rust + sphinx-needs is a natural fit for safety-critical and embedded teams
- **AI-powered analysis** — Pharaoh skills detect gaps, assess impact, and query traceability

## Target Audience

- Automotive and embedded engineers adopting Rust and traceable requirements
- Software developers who want formal traceability without heavyweight tooling
- Teams already using Sphinx who want structured requirements management

## Course Structure

Each `Lesson_NN/` directory is a self-contained project snapshot. Copy any lesson folder and start from there — no need to complete earlier lessons first.

| Lesson | Title | Key Concepts |
|--------|-------|--------------|
| 00 | Sphinx & RST Foundation | RST basics, first `.. req::` directive, ubproject.toml, schemas.json |
| 01 | Environment Setup | Rust + Actix scaffold, dual workflow (app + specs) |
| 02 | Creating the Constitution | `.. decision::` and `.. feature::` directives, first schema validation |
| 03 | Feature Specification | `.. req::`, `.. spec::`, `.. test::` with traceability links |
| 04 | Feature Implementation | `.. impl::` directives, schema enforces impl→spec links |
| 05 | Feature Validation | `needtable` traceability matrices, status updates, spec drift |
| 06 | Project Replanning | `.. risk::` directives, `needflow` diagrams, testing framework |
| 07 | The Second Feature Phase | Full cycle for agents/ailments, `needpie` charts |
| 08 | The MVP | All features, coverage reports, needs.json export |
| 09 | Legacy Support | Reverse-engineer specs from existing code (no docs, just code) |
| 10 | Build Your Own Workflow | Agent skills, GitHub Actions CI, pre-commit hooks |
| 11 | Pharaoh & Capstone | AI-powered gap analysis, impact analysis, course recap |

## Traceability Chain

The course builds this traceability chain progressively:

```
feature ──requires──▶ req ──specified_by──▶ spec ──implemented_by──▶ impl ──verified_by──▶ test
                       ▲                                                
            decision ──constrains──┘                                    
                 risk ──mitigates──┘                                    
```

## Need Types

| Directive | Prefix | Introduced | Purpose |
|-----------|--------|------------|---------|
| `feature` | `FEAT_` | Lesson 02 | High-level roadmap items |
| `decision` | `DEC_` | Lesson 02 | Architectural decisions |
| `req` | `REQ_` | Lesson 03 | Functional/non-functional requirements |
| `spec` | `SPEC_` | Lesson 03 | Design and implementation specifications |
| `test` | `TC_` | Lesson 03 | Validation criteria |
| `impl` | `IMPL_` | Lesson 04 | Implementation records |
| `risk` | `RISK_` | Lesson 06 | Risks and mitigations |

## Quick Start

```bash
# Pick a lesson (e.g., Lesson_02)
cp -r Lesson_02/ my-agentclinic/
cd my-agentclinic

# Build the specs
pip install sphinx "sphinx-needs[plotting]"
cd docs && sphinx-build -b html . _build/html && cd ..

# Build the app (Lesson 01+)
cargo build
cargo run
```

Or with [uv](https://docs.astral.sh/uv/):

```bash
cd docs
uv run --with sphinx --with "sphinx-needs[plotting]" sphinx-build -b html . _build/html
```

## Prerequisites

- **Python 3.10+** — for Sphinx and sphinx-needs
- **Rust** (via [rustup](https://rustup.rs/)) — for the application code
- **A coding agent** — Claude Code, Codex CLI, Gemini CLI, or similar
- **An IDE** — VS Code with [ubcode](https://marketplace.visualstudio.com/items?itemName=useblocks.ubcode) extension recommended

## Tech Stack

| Layer | Technology | Purpose |
|-------|-----------|---------|
| Spec tooling | Sphinx, sphinx-needs 8.0+, ubcode/ubc | Traceable requirements management |
| Validation | schemas.json, `ubc check` | Schema-based spec validation |
| Language | Rust | Application code |
| Web framework | Actix-web 4 | HTTP server |
| Templates | Askama | Compile-time checked HTML templates |
| Styling | PicoCSS | Minimal CSS, no build step |
| Database | SQLite via rusqlite | Embedded, zero infrastructure |
| Testing | cargo test | Native Rust testing |
| Capstone | [Pharaoh](https://github.com/useblocks/pharaoh) | AI-powered requirements engineering |

## AgentClinic Domain

A whimsical AI agent health clinic where:

- **Agents** are patients (GPT-4, Claude, Gemini, etc.)
- **Ailments** are degradation modes (Hallucination, Context Rot, Persona Collapse)
- **Treatments** are remediation prescriptions (Context Infusion, Prompt Recalibration)
- **Visits** follow a clinical workflow: triage → diagnosis → prescription → follow-up

## Project Layout

Each lesson snapshot follows this structure:

```
Lesson_NN/
├── docs/                          # Sphinx documentation (the specs)
│   ├── conf.py                    # Sphinx config
│   ├── ubproject.toml             # sphinx-needs types, links, fields
│   ├── schemas.json               # Need validation schema
│   ├── index.rst                  # Root toctree
│   ├── constitution/              # Mission, decisions, roadmap
│   ├── features/                  # Per-feature specs (req, spec, test)
│   ├── implementation/            # Implementation records
│   └── reports/                   # Traceability tables, charts, flows
├── src/                           # Rust source code
│   ├── main.rs
│   ├── routes/
│   ├── models.rs
│   ├── db.rs
│   └── templates/                 # Askama HTML templates
├── migrations/                    # SQLite migrations
├── Cargo.toml
└── README.md                      # Per-lesson instructions
```

## License

This course material is provided for educational purposes.
