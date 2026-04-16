# SDD Course Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Create 12 lesson snapshot directories (Lesson_00 through Lesson_11) for a spec-driven development course using sphinx-needs + Rust/Actix.

**Architecture:** Each lesson is a self-contained snapshot directory. Lessons build incrementally — Lesson_01 copies Lesson_00 and adds to it, Lesson_02 copies Lesson_01 and adds to it, etc. Each snapshot must build independently (both `sphinx-build` and `cargo build` where applicable).

**Tech Stack:** Sphinx + sphinx-needs (docs), Rust + Actix-web + Askama + rusqlite (app), PicoCSS (styling)

**Key reference:** `specs/course-design.md` contains the full design spec.

---

### Task 1: Repository Setup

**Files:**
- Create: `README.md`
- Create: `.gitignore`
- Create: `example_specs/AgentClinic-Mission.md`
- Create: `example_specs/AgentClinic-Tech-Stack.md`

- [ ] **Step 1: Create README.md**

```markdown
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
```

- [ ] **Step 2: Create .gitignore**

```gitignore
# Rust
target/
**/*.rs.bk
*.pdb

# Sphinx
_build/
docs/_build/

# Python
__pycache__/
*.pyc
*.pyo
.venv/
venv/

# SQLite
*.db
*.sqlite
*.sqlite3

# IDE
.idea/
.vscode/
*.swp
*.swo

# OS
.DS_Store
Thumbs.db

# Needs build artifacts
needs.json
```

- [ ] **Step 3: Create example_specs/AgentClinic-Mission.md**

The full AgentClinic mission document adapted from the original course. This serves as a reference for what a comprehensive spec looks like.

```markdown
# AgentClinic Mission

## Overview

AgentClinic is a full-stack web application that treats AI coding agents as patients in need
of clinical care. Agents check in with ailments like Hallucination, Context Rot, and Persona
Collapse, and receive treatments such as Context Infusion and Prompt Recalibration.

## Motivation

Coding agents are doing a lot of work. Hallucinations, context rot, memory issues, and
co-worker sub-agent coordination all take a toll on agent health. AgentClinic provides a
place where they can get help with their issues.

## Target Audience

- AI/ML engineers managing fleets of coding agents
- DevOps teams monitoring agent health
- Developers who appreciate a good parody

## Core Entities

### Agents (Patients)
- Name, model, framework
- Registration and check-in via API
- History of visits and ailments

### Ailments
| Code | Name | Severity |
|------|------|----------|
| HAL-001 | Hallucination | High |
| CTX-001 | Context Rot | Medium |
| CTX-002 | Context Overflow | High |
| DFT-001 | Instruction Drift | Medium |
| PRS-001 | Persona Collapse | High |
| RPT-001 | Repetition Syndrome | Low |
| REF-001 | Refusal Hyperactivity | Medium |
| LAT-001 | Latency Bloat | Low |
| TOK-001 | Token Diarrhea | Medium |
| COH-001 | Coherence Fragmentation | High |

### Treatments
- Context Infusion: Inject missing context into agent session
- Prompt Recalibration: Reset and refine system prompt
- Temperature Reduction: Lower sampling temperature
- Memory Flush: Clear and rebuild working memory
- Persona Reinforcement: Strengthen character consistency
- Response Pruning: Enforce concise output limits
- Guardrail Tuning: Adjust safety filter thresholds
- Session Restart: Clean restart with fresh context
- Load Balancing: Redistribute request queue
- Coherence Therapy: Structured output training

### Visits
Clinical workflow: Triage -> Diagnosis -> Prescription -> Follow-up
- Follow-up states: Resolved, Ongoing, Escalated

## Success Metrics

- Agent check-in to diagnosis < 2 seconds
- Treatment effectiveness tracked over time
- Dashboard shows real-time agent population health
```

- [ ] **Step 4: Create example_specs/AgentClinic-Tech-Stack.md**

```markdown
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
```

- [ ] **Step 5: Commit**

```bash
git add README.md .gitignore example_specs/
git commit -m "Add repository setup: README, gitignore, example specs"
```

---

### Task 2: Lesson 00 — Sphinx & RST Foundation

**Files:**
- Create: `Lesson_00/docs/conf.py`
- Create: `Lesson_00/docs/ubproject.toml`
- Create: `Lesson_00/docs/schemas.json`
- Create: `Lesson_00/docs/index.rst`
- Create: `Lesson_00/docs/getting_started.rst`
- Create: `Lesson_00/README.md`

- [ ] **Step 1: Create Lesson_00/docs/ubproject.toml**

This is the central sphinx-needs config. In L00 we start with just `req` and `spec` types for the crash course — the full set comes in later lessons.

```toml
"$schema" = "https://ubcode.useblocks.com/ubproject.schema.json"

[project]
name = "AgentClinic"
description = "Spec-Driven Development Course - AI Agent Health Clinic"
srcdir = "."

[needs]
build_json = true
id_required = true
id_regex = "[A-Z]{2,10}_\\d{3}"

extra_options = [
  "priority",
  "author",
]

[[needs.types]]
directive = "req"
title = "Requirement"
prefix = "REQ_"
color = "#FFB300"
style = "node"

[[needs.types]]
directive = "spec"
title = "Specification"
prefix = "SPEC_"
color = "#ec6dd7"
style = "node"

[[needs.extra_links]]
option = "specified_by"
outgoing = "specified by"
incoming = "specifies"
```

- [ ] **Step 2: Create Lesson_00/docs/schemas.json**

Minimal schema for L00 — just ID pattern validation.

```json
{
  "$defs": {
    "type-req": {
      "properties": {
        "type": { "const": "req" }
      }
    },
    "type-spec": {
      "properties": {
        "type": { "const": "spec" }
      }
    }
  },
  "schemas": [
    {
      "severity": "warning",
      "message": "ID must be uppercase with numbers and underscores",
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^[A-Z0-9_]+$" }
          }
        }
      }
    },
    {
      "id": "req",
      "select": {
        "$ref": "#/$defs/type-req"
      },
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^REQ_\\d{3}$" }
          }
        }
      }
    },
    {
      "id": "spec",
      "select": {
        "$ref": "#/$defs/type-spec"
      },
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^SPEC_\\d{3}$" }
          }
        }
      }
    }
  ]
}
```

- [ ] **Step 3: Create Lesson_00/docs/conf.py**

```python
project = "AgentClinic"
author = "SDD Course"
extensions = ["sphinx_needs"]
needs_from_toml = "ubproject.toml"

exclude_patterns = ["_build", "Thumbs.db", ".DS_Store"]
html_theme = "alabaster"
```

- [ ] **Step 4: Create Lesson_00/docs/index.rst**

```rst
AgentClinic — Spec-Driven Development
======================================

Welcome to the AgentClinic project. This documentation contains the formal
specifications for a web application that treats AI coding agents as patients
in need of clinical care.

This project uses `sphinx-needs <https://sphinx-needs.readthedocs.io/>`_ for
traceable requirements management.

.. toctree::
   :maxdepth: 2
   :caption: Contents

   getting_started
```

- [ ] **Step 5: Create Lesson_00/docs/getting_started.rst**

This file contains the first example need directives — the student's "hello world" for sphinx-needs.

```rst
Getting Started with Sphinx-Needs
=================================

Your first requirement
----------------------

Here is an example requirement using the ``.. req::`` directive:

.. req:: Agents can check in to the clinic
   :id: REQ_001
   :status: draft
   :priority: high
   :author: Course Student

   AI agents must be able to register as patients and check in to AgentClinic
   for treatment of their ailments.

Your first specification
------------------------

Specifications describe *how* a requirement will be met. Link them using
``:specified_by:``:

.. spec:: Agent check-in REST endpoint
   :id: SPEC_001
   :status: draft
   :specified_by: REQ_001

   Implement a ``POST /agents`` endpoint that accepts agent registration data
   (name, model, framework) and returns the created agent record.

Viewing traceability
--------------------

Notice that SPEC_001 links back to REQ_001. Sphinx-needs tracks these
relationships and can generate traceability reports. You will learn to use
``needtable`` and ``needflow`` directives in later lessons.
```

- [ ] **Step 6: Create Lesson_00/README.md**

```markdown
# Lesson 00: Sphinx & RST Foundation

## What You'll Learn

- RST basics: headings, directives, roles, toctree
- How to write your first sphinx-needs requirement and specification
- How ubproject.toml configures need types and links
- How schemas.json validates your specs

## Setup

```bash
# Create a virtual environment
python -m venv .venv
source .venv/bin/activate  # or .venv\Scripts\activate on Windows

# Install dependencies
pip install sphinx sphinx-needs

# Build the docs
cd docs
sphinx-build -b html . _build/html

# Open in browser
open _build/html/index.html  # or xdg-open on Linux
```

## Key Files

- `docs/conf.py` — Sphinx configuration, loads sphinx-needs extension
- `docs/ubproject.toml` — Defines need types (req, spec) and link types
- `docs/schemas.json` — Validates need objects (ID patterns, required fields)
- `docs/getting_started.rst` — Your first requirement and specification

## Try It

1. Build the docs and look at REQ_001 and SPEC_001
2. Try changing SPEC_001's ID to lowercase — rebuild and see the schema warning
3. Try removing the `:id:` field — see what happens with `id_required = true`
4. Add your own `.. req::` directive with ID `REQ_002`
```

- [ ] **Step 7: Verify Sphinx build**

```bash
cd Lesson_00/docs
python -m venv /tmp/sdd-test-venv
source /tmp/sdd-test-venv/bin/activate
pip install sphinx sphinx-needs
sphinx-build -b html . _build/html
```

Expected: Build succeeds, `_build/html/index.html` generated with rendered needs.

- [ ] **Step 8: Commit**

```bash
git add Lesson_00/
git commit -m "Add Lesson 00: Sphinx & RST Foundation"
```

---

### Task 3: Lesson 01 — Environment Setup

**Files:**
- Copy: `Lesson_00/` -> `Lesson_01/`
- Create: `Lesson_01/Cargo.toml`
- Create: `Lesson_01/src/main.rs`
- Create: `Lesson_01/README.md` (overwrite)

- [ ] **Step 1: Copy Lesson_00 to Lesson_01**

```bash
cp -r Lesson_00/ Lesson_01/
rm -rf Lesson_01/docs/_build
```

- [ ] **Step 2: Create Lesson_01/Cargo.toml**

```toml
[package]
name = "agentclinic"
version = "0.1.0"
edition = "2021"

[dependencies]
actix-web = "4"
askama = "0.12"
askama_actix = "0.14"
rusqlite = { version = "0.31", features = ["bundled"] }
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

- [ ] **Step 3: Create Lesson_01/src/main.rs**

```rust
use actix_web::{web, App, HttpResponse, HttpServer};

async fn index() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body("<h1>AgentClinic</h1><p>The clinic is open.</p>")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Starting AgentClinic on http://127.0.0.1:8080");
    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(index))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
```

- [ ] **Step 4: Update Lesson_01/README.md**

```markdown
# Lesson 01: Environment Setup

## What You'll Learn

- Set up a Rust project alongside the Sphinx docs project
- The dual workflow: `cargo run` for the app, `sphinx-build` for specs
- How the two sides of the project (code + specs) coexist

## Setup

```bash
# Install Rust (if needed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build and run the app
cargo build
cargo run
# Visit http://127.0.0.1:8080

# Build the specs (in a separate terminal)
cd docs
python -m venv .venv && source .venv/bin/activate
pip install sphinx sphinx-needs
sphinx-build -b html . _build/html
```

## Project Structure

```
Lesson_01/
├── docs/           # Sphinx specs (from Lesson 00)
│   ├── conf.py
│   ├── ubproject.toml
│   ├── schemas.json
│   ├── index.rst
│   └── getting_started.rst
├── src/
│   └── main.rs     # Actix-web hello world
└── Cargo.toml
```

## Key Concept

You now have two build systems side by side:
- `cargo build` / `cargo run` — builds and runs the Rust application
- `sphinx-build` — builds the specification documents

The specs in `docs/` describe *what* to build. The code in `src/` is *how* it's built. As the course progresses, you'll see how sphinx-needs links these two worlds together.
```

- [ ] **Step 5: Verify both builds**

```bash
cd Lesson_01
cargo build
cd docs && sphinx-build -b html . _build/html
```

Expected: Both succeed. Cargo compiles the Actix app; Sphinx renders the docs.

- [ ] **Step 6: Commit**

```bash
git add Lesson_01/
git commit -m "Add Lesson 01: Environment Setup (Rust + Sphinx scaffold)"
```

---

### Task 4: Lesson 02 — Creating the Constitution

**Files:**
- Copy: `Lesson_01/` -> `Lesson_02/`
- Modify: `Lesson_02/docs/ubproject.toml` (add feature, decision types)
- Modify: `Lesson_02/docs/schemas.json` (add feature, decision validation)
- Modify: `Lesson_02/docs/index.rst` (add constitution toctree)
- Create: `Lesson_02/docs/constitution/index.rst`
- Create: `Lesson_02/docs/constitution/mission.rst`
- Create: `Lesson_02/docs/constitution/decisions.rst`
- Create: `Lesson_02/docs/constitution/roadmap.rst`
- Create: `Lesson_02/README.md` (overwrite)

- [ ] **Step 1: Copy Lesson_01 to Lesson_02**

```bash
cp -r Lesson_01/ Lesson_02/
rm -rf Lesson_02/docs/_build Lesson_02/target
mkdir -p Lesson_02/docs/constitution
```

- [ ] **Step 2: Update Lesson_02/docs/ubproject.toml**

Replace entire file — adds `feature` and `decision` types plus new link types.

```toml
"$schema" = "https://ubcode.useblocks.com/ubproject.schema.json"

[project]
name = "AgentClinic"
description = "Spec-Driven Development Course - AI Agent Health Clinic"
srcdir = "."

[needs]
build_json = true
id_required = true
id_regex = "[A-Z]{2,10}_\\d{3}"

extra_options = [
  "priority",
  "author",
]

# --- Need Types ---

[[needs.types]]
directive = "feature"
title = "Feature"
prefix = "FEAT_"
color = "#BFD8D2"
style = "rectangle"

[[needs.types]]
directive = "req"
title = "Requirement"
prefix = "REQ_"
color = "#FFB300"
style = "node"

[[needs.types]]
directive = "spec"
title = "Specification"
prefix = "SPEC_"
color = "#ec6dd7"
style = "node"

[[needs.types]]
directive = "decision"
title = "Decision"
prefix = "DEC_"
color = "#A8D8EA"
style = "rectangle"

# --- Link Types ---

[[needs.extra_links]]
option = "requires"
outgoing = "requires"
incoming = "required by"

[[needs.extra_links]]
option = "specified_by"
outgoing = "specified by"
incoming = "specifies"

[[needs.extra_links]]
option = "constrains"
outgoing = "constrains"
incoming = "constrained by"
```

- [ ] **Step 3: Update Lesson_02/docs/schemas.json**

Replace entire file — adds validation for feature and decision types.

```json
{
  "$defs": {
    "type-feature": {
      "properties": {
        "type": { "const": "feature" }
      }
    },
    "type-req": {
      "properties": {
        "type": { "const": "req" }
      }
    },
    "type-spec": {
      "properties": {
        "type": { "const": "spec" }
      }
    },
    "type-decision": {
      "properties": {
        "type": { "const": "decision" }
      }
    }
  },
  "schemas": [
    {
      "severity": "warning",
      "message": "ID must be uppercase with numbers and underscores",
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^[A-Z0-9_]+$" }
          }
        }
      }
    },
    {
      "id": "feature",
      "select": { "$ref": "#/$defs/type-feature" },
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^FEAT_\\d{3}$" },
            "status": { "enum": ["draft", "planned", "in_progress", "done"] }
          }
        }
      }
    },
    {
      "id": "req",
      "select": { "$ref": "#/$defs/type-req" },
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^REQ_\\d{3}$" },
            "priority": { "enum": ["high", "medium", "low"] }
          },
          "required": ["priority"]
        }
      }
    },
    {
      "id": "spec",
      "select": { "$ref": "#/$defs/type-spec" },
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^SPEC_\\d{3}$" },
            "status": { "enum": ["draft", "review", "approved"] }
          }
        }
      }
    },
    {
      "id": "decision",
      "select": { "$ref": "#/$defs/type-decision" },
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^DEC_\\d{3}$" },
            "status": { "enum": ["proposed", "accepted", "superseded"] }
          }
        }
      }
    }
  ]
}
```

- [ ] **Step 4: Update Lesson_02/docs/index.rst**

```rst
AgentClinic — Spec-Driven Development
======================================

Welcome to the AgentClinic project. This documentation contains the formal
specifications for a web application that treats AI coding agents as patients
in need of clinical care.

This project uses `sphinx-needs <https://sphinx-needs.readthedocs.io/>`_ for
traceable requirements management.

.. toctree::
   :maxdepth: 2
   :caption: Contents

   getting_started
   constitution/index
```

- [ ] **Step 5: Create Lesson_02/docs/constitution/index.rst**

```rst
Constitution
============

The project constitution captures the foundational decisions that guide all
feature development. It consists of three parts:

- **Mission** — Why this project exists, who it serves
- **Decisions** — Key architectural and technology choices
- **Roadmap** — Planned features in delivery order

.. toctree::
   :maxdepth: 1

   mission
   decisions
   roadmap
```

- [ ] **Step 6: Create Lesson_02/docs/constitution/mission.rst**

```rst
Mission
=======

AgentClinic is a full-stack web application that treats AI coding agents as
patients in need of clinical care. Agents check in with ailments like
Hallucination, Context Rot, and Persona Collapse, and receive treatments
such as Context Infusion and Prompt Recalibration.

Vision
------

Coding agents are doing a lot of work. Hallucinations, context rot, memory
issues, and co-worker sub-agent coordination all take a toll on agent health.
AgentClinic provides a place where they can get help with their issues.

Target Audience
---------------

- AI/ML engineers managing fleets of coding agents
- DevOps teams monitoring agent health
- Developers who appreciate a good parody of Pet Clinic

Scope
-----

AgentClinic is an MVP web application deployed on a private, secured network.
It provides:

- Agent registration and check-in
- An ailment catalog with severity levels
- A treatment catalog with effectiveness tracking
- A visit workflow (triage, diagnosis, prescription, follow-up)
- A dashboard for operators
```

- [ ] **Step 7: Create Lesson_02/docs/constitution/decisions.rst**

```rst
Decisions
=========

Key architectural and technology decisions for AgentClinic. Each decision is
tracked as a ``.. decision::`` directive with a unique ID.

.. needtable::
   :types: decision
   :style: table
   :columns: id;title;status

Language & Runtime
------------------

.. decision:: Use Rust as the implementation language
   :id: DEC_001
   :status: accepted
   :author: Course Architect

   Rust provides memory safety without garbage collection, making it suitable
   for automotive and embedded audiences. The strict compiler reinforces the
   spec-driven methodology — if the spec says it, the types enforce it.

.. decision:: Use Actix-web as the web framework
   :id: DEC_002
   :status: accepted
   :author: Course Architect

   Actix-web is mature, performant, and has strong community support.
   It runs on Tokio and provides a familiar middleware-based architecture.

Templating & Styling
--------------------

.. decision:: Use Askama for server-side templating
   :id: DEC_003
   :status: accepted
   :author: Course Architect

   Askama checks templates at compile time, aligning with the spec-driven
   philosophy of catching errors early. No client-side JavaScript required.

.. decision:: Use PicoCSS for styling
   :id: DEC_004
   :status: accepted
   :author: Course Architect

   PicoCSS is a classless CSS framework that provides modern, responsive
   styling with zero build step. Keeps the focus on specs, not CSS.

Data Layer
----------

.. decision:: Use SQLite via rusqlite for data persistence
   :id: DEC_005
   :status: accepted
   :author: Course Architect

   SQLite is embedded, requires zero infrastructure, and stores everything
   in a single file. Perfect for an MVP on a private network.

.. decision:: Use raw SQL instead of an ORM
   :id: DEC_006
   :status: accepted
   :author: Course Architect

   Raw SQL via rusqlite keeps the data layer transparent and teaches
   students to think about their schema explicitly. No magic.
```

- [ ] **Step 8: Create Lesson_02/docs/constitution/roadmap.rst**

```rst
Roadmap
=======

Planned features in delivery order. Each feature is a ``.. feature::``
directive linked to the decisions that constrain it.

.. feature:: Hello Actix
   :id: FEAT_001
   :status: planned
   :constrains: DEC_001, DEC_002

   Basic Actix-web server with a single route returning an HTML page.
   Validates that the Rust toolchain and project structure work end to end.

.. feature:: Base Layout
   :id: FEAT_002
   :status: planned
   :constrains: DEC_003, DEC_004

   Askama layout template with header, main, and footer sections.
   PicoCSS integration for responsive styling.

.. feature:: Agent List and Detail
   :id: FEAT_003
   :status: planned
   :constrains: DEC_005, DEC_006

   SQLite database with agents table. Migration, seed data, list page
   showing all agents, and detail page for a single agent.

.. feature:: Ailments and Treatments Catalog
   :id: FEAT_004
   :status: planned
   :constrains: DEC_005, DEC_006

   Ailments and treatments tables with many-to-many relationships.
   List pages for browsing the catalog.

.. feature:: Visit Workflow
   :id: FEAT_005
   :status: planned
   :constrains: DEC_005

   Visit booking form, triage state machine, diagnosis, prescription,
   and follow-up tracking.

.. feature:: Dashboard
   :id: FEAT_006
   :status: planned

   Summary statistics page showing agent population health, ailment
   trends, and treatment effectiveness.
```

- [ ] **Step 9: Update Lesson_02/README.md**

```markdown
# Lesson 02: Creating the Constitution

## What You'll Learn

- Write a project constitution using sphinx-needs directives
- Use `.. decision::` to track architectural choices with unique IDs
- Use `.. feature::` to define roadmap phases
- Use `needtable` to generate a summary of all decisions
- Experience your first schema validation error

## What Changed from Lesson 01

- Added `feature` and `decision` need types to `ubproject.toml`
- Added `requires` and `constrains` link types
- Expanded `schemas.json` with validation rules for new types
- Created `docs/constitution/` with mission, decisions, and roadmap

## Try It

1. Build the docs and browse the constitution pages
2. Look at how `needtable` renders all decisions in a table
3. Try adding a decision with status `"invalid"` — see the schema violation
4. Try removing `:id:` from a feature — see `id_required` in action
5. Add your own `.. decision::` for a choice you'd make differently

## Key Concept

The constitution captures *project-level* decisions as traceable objects.
Unlike plain markdown, each decision has a unique ID, a status, and can
be linked to the features it constrains. This is the foundation that
makes spec-driven development rigorous.
```

- [ ] **Step 10: Verify build**

```bash
cd Lesson_02/docs
sphinx-build -b html . _build/html
```

Expected: Build succeeds. Constitution pages render with need objects. Needtable shows all decisions.

- [ ] **Step 11: Commit**

```bash
git add Lesson_02/
git commit -m "Add Lesson 02: Creating the Constitution (decisions, features, roadmap)"
```

---

### Task 5: Lesson 03 — Feature Specification

**Files:**
- Copy: `Lesson_02/` -> `Lesson_03/`
- Modify: `Lesson_03/docs/schemas.json` (add network validation)
- Modify: `Lesson_03/docs/index.rst` (add features toctree)
- Create: `Lesson_03/docs/features/index.rst`
- Create: `Lesson_03/docs/features/hello_actix/requirements.rst`
- Create: `Lesson_03/docs/features/hello_actix/plan.rst`
- Create: `Lesson_03/docs/features/hello_actix/validation.rst`
- Modify: `Lesson_03/docs/constitution/roadmap.rst` (FEAT_001 status -> in_progress)
- Create: `Lesson_03/README.md` (overwrite)

- [ ] **Step 1: Copy Lesson_02 to Lesson_03**

```bash
cp -r Lesson_02/ Lesson_03/
rm -rf Lesson_03/docs/_build Lesson_03/target
mkdir -p Lesson_03/docs/features/hello_actix
```

- [ ] **Step 2: Add `test` type to Lesson_03/docs/ubproject.toml**

Append after the `decision` type block:

```toml
[[needs.types]]
directive = "test"
title = "Test Case"
prefix = "TC_"
color = "#A6BDD7"
style = "node"
```

And add the link type:

```toml
[[needs.extra_links]]
option = "verified_by"
outgoing = "verified by"
incoming = "verifies"
```

- [ ] **Step 3: Update Lesson_03/docs/schemas.json**

Replace entire file — adds `test` type validation and first network validation rules.

```json
{
  "$defs": {
    "type-feature": {
      "properties": { "type": { "const": "feature" } }
    },
    "type-req": {
      "properties": { "type": { "const": "req" } }
    },
    "type-spec": {
      "properties": { "type": { "const": "spec" } }
    },
    "type-decision": {
      "properties": { "type": { "const": "decision" } }
    },
    "type-test": {
      "properties": { "type": { "const": "test" } }
    }
  },
  "schemas": [
    {
      "severity": "warning",
      "message": "ID must be uppercase with numbers and underscores",
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^[A-Z0-9_]+$" }
          }
        }
      }
    },
    {
      "id": "feature",
      "select": { "$ref": "#/$defs/type-feature" },
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^FEAT_\\d{3}$" },
            "status": { "enum": ["draft", "planned", "in_progress", "done"] }
          }
        }
      }
    },
    {
      "id": "req",
      "select": { "$ref": "#/$defs/type-req" },
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^REQ_\\d{3}$" },
            "priority": { "enum": ["high", "medium", "low"] }
          },
          "required": ["priority"]
        }
      }
    },
    {
      "id": "spec",
      "select": { "$ref": "#/$defs/type-spec" },
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^SPEC_\\d{3}$" },
            "status": { "enum": ["draft", "review", "approved"] }
          }
        }
      }
    },
    {
      "id": "decision",
      "select": { "$ref": "#/$defs/type-decision" },
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^DEC_\\d{3}$" },
            "status": { "enum": ["proposed", "accepted", "superseded"] }
          }
        }
      }
    },
    {
      "id": "test",
      "select": { "$ref": "#/$defs/type-test" },
      "validate": {
        "local": {
          "properties": {
            "id": { "pattern": "^TC_\\d{3}$" },
            "test_type": { "enum": ["automated", "manual", "smoke"] }
          },
          "required": ["test_type"]
        }
      }
    },
    {
      "id": "req-links-feature",
      "severity": "warning",
      "message": "Requirement should link to at least one feature via 'requires'",
      "select": { "$ref": "#/$defs/type-req" },
      "validate": {
        "network": {
          "requires": {
            "minContains": 1
          }
        }
      }
    },
    {
      "id": "spec-links-req",
      "severity": "warning",
      "message": "Specification should link to at least one requirement via 'specified_by'",
      "select": { "$ref": "#/$defs/type-spec" },
      "validate": {
        "network": {
          "specified_by": {
            "minContains": 1
          }
        }
      }
    }
  ]
}
```

- [ ] **Step 4: Update Lesson_03/docs/constitution/roadmap.rst**

Change FEAT_001 status from `planned` to `in_progress`:

```rst
.. feature:: Hello Actix
   :id: FEAT_001
   :status: in_progress
   :constrains: DEC_001, DEC_002
```

- [ ] **Step 5: Update Lesson_03/docs/index.rst**

```rst
AgentClinic — Spec-Driven Development
======================================

Welcome to the AgentClinic project. This documentation contains the formal
specifications for a web application that treats AI coding agents as patients
in need of clinical care.

This project uses `sphinx-needs <https://sphinx-needs.readthedocs.io/>`_ for
traceable requirements management.

.. toctree::
   :maxdepth: 2
   :caption: Contents

   getting_started
   constitution/index
   features/index
```

- [ ] **Step 6: Create Lesson_03/docs/features/index.rst**

```rst
Features
========

Feature specifications organized by roadmap phase. Each feature has three
documents:

- **Requirements** — What the feature must do (``.. req::``)
- **Plan** — How it will be built (``.. spec::``)
- **Validation** — How we verify it works (``.. test::``)

.. toctree::
   :maxdepth: 2

   hello_actix/requirements
   hello_actix/plan
   hello_actix/validation
```

- [ ] **Step 7: Create Lesson_03/docs/features/hello_actix/requirements.rst**

```rst
Hello Actix — Requirements
==========================

Requirements for :need:`FEAT_001` (Hello Actix).

.. req:: Single route returns HTML
   :id: REQ_001
   :status: open
   :priority: high
   :requires: FEAT_001

   The application must serve a single ``GET /`` route that returns an HTML
   page with the AgentClinic name and a welcome message.

.. req:: Server binds to configurable port
   :id: REQ_002
   :status: open
   :priority: medium
   :requires: FEAT_001

   The server must bind to ``127.0.0.1:8080`` by default. The port should
   be easy to change in the source code.

.. req:: Strict TypeScript-equivalent compiler settings
   :id: REQ_003
   :status: open
   :priority: high
   :requires: FEAT_001

   The Rust project must compile with no warnings. Use ``#![deny(warnings)]``
   or equivalent Clippy configuration to enforce strict compilation.

.. req:: Placeholder home page with clinic branding
   :id: REQ_004
   :status: open
   :priority: medium
   :requires: FEAT_001

   The home page must include the AgentClinic name, a tagline, and a
   placeholder message indicating the clinic is open for business.
```

- [ ] **Step 8: Create Lesson_03/docs/features/hello_actix/plan.rst**

```rst
Hello Actix — Plan
==================

Specifications for implementing :need:`FEAT_001`. Each spec links to the
requirement it fulfills.

Group 1: Project Scaffold
-------------------------

.. spec:: Cargo project with Actix-web dependency
   :id: SPEC_001
   :status: draft
   :specified_by: REQ_001, REQ_002

   Create ``Cargo.toml`` with actix-web 4.x, tokio, and serde dependencies.
   Set edition to 2021.

.. spec:: Main entry point with Actix HttpServer
   :id: SPEC_002
   :status: draft
   :specified_by: REQ_002

   ``src/main.rs`` creates an ``HttpServer`` bound to ``127.0.0.1:8080``
   with a single ``App`` containing the index route.

Group 2: Home Page
------------------

.. spec:: Index route handler returning HTML
   :id: SPEC_003
   :status: draft
   :specified_by: REQ_001, REQ_004

   ``GET /`` handler returns ``HttpResponse::Ok()`` with content type
   ``text/html`` and an HTML body containing the AgentClinic branding.

.. spec:: Strict compiler configuration
   :id: SPEC_004
   :status: draft
   :specified_by: REQ_003

   Add ``#![deny(warnings)]`` to ``src/main.rs`` or configure via
   ``Cargo.toml`` / ``.cargo/config.toml`` to ensure zero-warning builds.
```

- [ ] **Step 9: Create Lesson_03/docs/features/hello_actix/validation.rst**

```rst
Hello Actix — Validation
========================

Test cases for verifying :need:`FEAT_001` implementation.

Automated
---------

.. test:: Project compiles with no warnings
   :id: TC_001
   :status: draft
   :test_type: automated
   :verified_by: SPEC_004

   Run ``cargo build`` and ``cargo clippy``. Both must complete with zero
   warnings and zero errors.

.. test:: Server starts and responds to GET /
   :id: TC_002
   :status: draft
   :test_type: automated
   :verified_by: SPEC_002, SPEC_003

   Start the server, send ``GET http://127.0.0.1:8080/``, and assert the
   response status is 200 and the body contains "AgentClinic".

Manual
------

.. test:: Home page displays clinic branding
   :id: TC_003
   :status: draft
   :test_type: manual
   :verified_by: SPEC_003

   Open ``http://127.0.0.1:8080/`` in a browser. Verify the page shows
   the AgentClinic name, a tagline, and a welcome message. The page should
   look intentional, not like a raw HTML dump.
```

- [ ] **Step 10: Update Lesson_03/README.md**

```markdown
# Lesson 03: Feature Specification

## What You'll Learn

- Write feature requirements using `.. req::` directives linked to features
- Write specifications using `.. spec::` directives linked to requirements
- Write test cases using `.. test::` directives linked to specifications
- Experience network schema validation (req must link to a feature)
- The three-file pattern: requirements.rst, plan.rst, validation.rst

## What Changed from Lesson 02

- Added `test` need type and `verified_by` link type to `ubproject.toml`
- Added network validation rules to `schemas.json`
- Created `docs/features/hello_actix/` with requirements, plan, validation
- Updated FEAT_001 status to `in_progress`

## Try It

1. Build the docs and explore the feature spec pages
2. Notice how SPEC_001 links back to REQ_001 — click the link
3. Try creating a `.. req::` without `:requires: FEAT_001` — see the network warning
4. Try creating a `.. test::` without `:test_type:` — see the schema violation
5. Add a new requirement REQ_005 for something you'd want in Hello Actix

## Key Concept

Every requirement traces to a feature, every spec traces to a requirement,
every test traces to a spec. This chain is what makes sphinx-needs powerful —
you can always answer "why does this code exist?" by following the links back.
```

- [ ] **Step 11: Verify build**

```bash
cd Lesson_03/docs && sphinx-build -b html . _build/html
```

Expected: Build succeeds. Feature spec pages render with linked need objects.

- [ ] **Step 12: Commit**

```bash
git add Lesson_03/
git commit -m "Add Lesson 03: Feature Specification (reqs, specs, tests with traceability)"
```

---

### Task 6: Lesson 04 — Feature Implementation

**Files:**
- Copy: `Lesson_03/` -> `Lesson_04/`
- Modify: `Lesson_04/docs/ubproject.toml` (add impl type)
- Modify: `Lesson_04/docs/schemas.json` (add impl validation + impl-links-spec network rule)
- Modify: `Lesson_04/docs/index.rst` (add implementation toctree)
- Create: `Lesson_04/docs/implementation/index.rst`
- Create: `Lesson_04/docs/implementation/hello_actix.rst`
- Modify: `Lesson_04/src/main.rs` (implement against specs)
- Create: `Lesson_04/src/templates/index.html` (Askama template)
- Modify: `Lesson_04/Cargo.toml` (add cargo-watch to dev-dependencies section in README)
- Create: `Lesson_04/README.md` (overwrite)

- [ ] **Step 1: Copy Lesson_03 to Lesson_04**

```bash
cp -r Lesson_03/ Lesson_04/
rm -rf Lesson_04/docs/_build Lesson_04/target
mkdir -p Lesson_04/docs/implementation Lesson_04/src/templates
```

- [ ] **Step 2: Add `impl` type to Lesson_04/docs/ubproject.toml**

Add after the `decision` type block:

```toml
[[needs.types]]
directive = "impl"
title = "Implementation"
prefix = "IMPL_"
color = "#fa8638"
style = "node"
```

And add the link type:

```toml
[[needs.extra_links]]
option = "implemented_by"
outgoing = "implemented by"
incoming = "implements"
```

- [ ] **Step 3: Update Lesson_04/docs/schemas.json**

Add `type-impl` definition to `$defs`:

```json
"type-impl": {
  "properties": { "type": { "const": "impl" } }
}
```

Add these schema entries to the `schemas` array:

```json
{
  "id": "impl",
  "select": { "$ref": "#/$defs/type-impl" },
  "validate": {
    "local": {
      "properties": {
        "id": { "pattern": "^IMPL_\\d{3}$" }
      }
    }
  }
},
{
  "id": "impl-links-spec",
  "severity": "violation",
  "message": "Implementation MUST link to at least one specification",
  "select": { "$ref": "#/$defs/type-impl" },
  "validate": {
    "network": {
      "implemented_by": {
        "minContains": 1
      }
    }
  }
}
```

- [ ] **Step 4: Create Lesson_04/src/templates/index.html**

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>AgentClinic</title>
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/@picocss/pico@2/css/pico.min.css">
</head>
<body>
    <header class="container">
        <h1>AgentClinic</h1>
        <p><em>Where AI agents come to heal</em></p>
    </header>
    <main class="container">
        <section>
            <h2>The clinic is open</h2>
            <p>
                Welcome to AgentClinic. We treat the ailments that plague
                hardworking AI agents: Hallucination, Context Rot, Persona
                Collapse, and more.
            </p>
            <p>
                Whether your agent suffers from Token Diarrhea or Refusal
                Hyperactivity, our treatments — from Context Infusion to
                Prompt Recalibration — will get them back on their feet.
            </p>
        </section>
    </main>
    <footer class="container">
        <small>AgentClinic &copy; 2026 — Spec-Driven Development Course</small>
    </footer>
</body>
</html>
```

- [ ] **Step 5: Update Lesson_04/src/main.rs**

```rust
use actix_web::{web, App, HttpResponse, HttpServer};
use askama::Template;

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate;

async fn index() -> HttpResponse {
    let template = IndexTemplate;
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Starting AgentClinic on http://127.0.0.1:8080");
    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(index))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
```

- [ ] **Step 6: Update Lesson_04/docs/index.rst**

```rst
AgentClinic — Spec-Driven Development
======================================

Welcome to the AgentClinic project. This documentation contains the formal
specifications for a web application that treats AI coding agents as patients
in need of clinical care.

This project uses `sphinx-needs <https://sphinx-needs.readthedocs.io/>`_ for
traceable requirements management.

.. toctree::
   :maxdepth: 2
   :caption: Contents

   getting_started
   constitution/index
   features/index
   implementation/index
```

- [ ] **Step 7: Create Lesson_04/docs/implementation/index.rst**

```rst
Implementation
==============

Implementation records linking source code to specifications.

.. toctree::
   :maxdepth: 1

   hello_actix
```

- [ ] **Step 8: Create Lesson_04/docs/implementation/hello_actix.rst**

```rst
Hello Actix — Implementation
=============================

Implementation records for :need:`FEAT_001`.

.. impl:: Cargo project scaffold
   :id: IMPL_001
   :status: done
   :implemented_by: SPEC_001

   ``Cargo.toml`` configured with actix-web 4.x, askama, tokio, and serde.
   Project compiles and runs.

   Source: ``Cargo.toml``

.. impl:: Actix HttpServer entry point
   :id: IMPL_002
   :status: done
   :implemented_by: SPEC_002

   ``src/main.rs`` creates an ``HttpServer`` bound to ``127.0.0.1:8080``
   with the index route handler.

   Source: ``src/main.rs``

.. impl:: Index page with Askama template
   :id: IMPL_003
   :status: done
   :implemented_by: SPEC_003

   ``GET /`` renders ``src/templates/index.html`` using Askama. The page
   includes AgentClinic branding, tagline, and welcome text with PicoCSS
   styling.

   Source: ``src/main.rs:6-13``, ``src/templates/index.html``

.. impl:: Strict compilation enforced
   :id: IMPL_004
   :status: done
   :implemented_by: SPEC_004

   Project compiles with zero warnings under default Rust compiler settings.
   Clippy passes cleanly.

   Verification: ``cargo clippy -- -D warnings``
```

- [ ] **Step 9: Update Lesson_04/README.md**

```markdown
# Lesson 04: Feature Implementation

## What You'll Learn

- Implement a feature in Rust against traceable specs
- Write `.. impl::` directives that link code to specifications
- Experience the impl->spec network validation rule (violation, not warning)
- See the full chain: feature -> req -> spec -> impl

## What Changed from Lesson 03

- Added `impl` need type and `implemented_by` link type to `ubproject.toml`
- Added impl validation + `impl-links-spec` network rule to `schemas.json`
- Updated `src/main.rs` with Askama template rendering
- Created `src/templates/index.html` with PicoCSS
- Created `docs/implementation/hello_actix.rst` with impl directives

## Try It

1. Run `cargo run` and visit http://127.0.0.1:8080
2. Build the docs and check the implementation page
3. Follow the traceability: IMPL_003 -> SPEC_003 -> REQ_001 -> FEAT_001
4. Try creating an `.. impl::` without `:implemented_by:` — see the violation
5. Notice the difference: missing impl->spec link is a **violation** (blocks),
   while missing req->feature link was only a **warning** (allows)

## Key Concept

Implementation records create the bridge between specs and code. The schema
enforces that every implementation must link to a specification — code without
a spec is the anti-pattern this course teaches against.
```

- [ ] **Step 10: Verify both builds**

```bash
cd Lesson_04
cargo build
cd docs && sphinx-build -b html . _build/html
```

Expected: Cargo compiles with Askama template. Sphinx renders impl directives with links.

- [ ] **Step 11: Commit**

```bash
git add Lesson_04/
git commit -m "Add Lesson 04: Feature Implementation (impl directives, Askama templates)"
```

---

### Task 7: Lesson 05 — Feature Validation

**Files:**
- Copy: `Lesson_04/` -> `Lesson_05/`
- Modify: `Lesson_05/docs/features/hello_actix/validation.rst` (update statuses to pass)
- Modify: `Lesson_05/docs/features/hello_actix/plan.rst` (update statuses to approved)
- Modify: `Lesson_05/docs/constitution/roadmap.rst` (FEAT_001 -> done)
- Create: `Lesson_05/docs/reports/index.rst`
- Create: `Lesson_05/docs/reports/traceability.rst`
- Modify: `Lesson_05/docs/index.rst` (add reports toctree)
- Create: `Lesson_05/README.md` (overwrite)

- [ ] **Step 1: Copy Lesson_04 to Lesson_05**

```bash
cp -r Lesson_04/ Lesson_05/
rm -rf Lesson_05/docs/_build Lesson_05/target
mkdir -p Lesson_05/docs/reports
```

- [ ] **Step 2: Update test statuses in Lesson_05/docs/features/hello_actix/validation.rst**

Change all ``:status: draft`` to ``:status: pass``:

```rst
Hello Actix — Validation
========================

Test cases for verifying :need:`FEAT_001` implementation.

Automated
---------

.. test:: Project compiles with no warnings
   :id: TC_001
   :status: pass
   :test_type: automated
   :verified_by: SPEC_004

   Run ``cargo build`` and ``cargo clippy``. Both must complete with zero
   warnings and zero errors.

.. test:: Server starts and responds to GET /
   :id: TC_002
   :status: pass
   :test_type: automated
   :verified_by: SPEC_002, SPEC_003

   Start the server, send ``GET http://127.0.0.1:8080/``, and assert the
   response status is 200 and the body contains "AgentClinic".

Manual
------

.. test:: Home page displays clinic branding
   :id: TC_003
   :status: pass
   :test_type: manual
   :verified_by: SPEC_003

   Open ``http://127.0.0.1:8080/`` in a browser. Verify the page shows
   the AgentClinic name, a tagline, and a welcome message. The page should
   look intentional, not like a raw HTML dump.
```

- [ ] **Step 3: Update spec statuses in Lesson_05/docs/features/hello_actix/plan.rst**

Change all ``:status: draft`` to ``:status: approved``.

- [ ] **Step 4: Update FEAT_001 status in Lesson_05/docs/constitution/roadmap.rst**

Change ``:status: in_progress`` to ``:status: done`` for FEAT_001.

- [ ] **Step 5: Update Lesson_05/docs/index.rst**

```rst
AgentClinic — Spec-Driven Development
======================================

Welcome to the AgentClinic project. This documentation contains the formal
specifications for a web application that treats AI coding agents as patients
in need of clinical care.

This project uses `sphinx-needs <https://sphinx-needs.readthedocs.io/>`_ for
traceable requirements management.

.. toctree::
   :maxdepth: 2
   :caption: Contents

   getting_started
   constitution/index
   features/index
   implementation/index
   reports/index
```

- [ ] **Step 6: Create Lesson_05/docs/reports/index.rst**

```rst
Reports
=======

Traceability reports generated from sphinx-needs data.

.. toctree::
   :maxdepth: 1

   traceability
```

- [ ] **Step 7: Create Lesson_05/docs/reports/traceability.rst**

```rst
Traceability Matrix
===================

Full traceability from features through to test results.

Features
--------

.. needtable::
   :types: feature
   :style: table
   :columns: id;title;status

Requirements
------------

.. needtable::
   :types: req
   :style: table
   :columns: id;title;status;priority

Requirements to Specifications
------------------------------

.. needtable::
   :types: spec
   :style: table
   :columns: id;title;status;specified_by

Specifications to Implementations
----------------------------------

.. needtable::
   :types: impl
   :style: table
   :columns: id;title;status;implemented_by

Test Results
------------

.. needtable::
   :types: test
   :style: table
   :columns: id;title;status;test_type;verified_by
```

- [ ] **Step 8: Update Lesson_05/README.md**

```markdown
# Lesson 05: Feature Validation

## What You'll Learn

- Use `needtable` to generate traceability matrices
- Update need statuses as work progresses (draft -> approved -> pass)
- Identify and fix spec drift (spec says one thing, code does another)
- Complete the feature cycle: spec -> implement -> validate -> merge

## What Changed from Lesson 04

- Updated test case statuses to `pass`
- Updated spec statuses to `approved`
- Updated FEAT_001 status to `done`
- Created `docs/reports/traceability.rst` with needtable matrices

## Try It

1. Build the docs and browse the traceability report
2. Follow the chain: FEAT_001 -> REQ_001 -> SPEC_003 -> IMPL_003 -> TC_003
3. Change a test status back to `fail` and rebuild — see the report update
4. Try adding a new requirement REQ_005 with no spec or impl — the traceability
   matrix will show the gap (req exists, but nothing implements it)

## Key Concept

The traceability matrix is the payoff of disciplined spec writing. You can now
answer questions like:
- "Is every requirement covered by a test?" (look for reqs without tests)
- "What feature does this code serve?" (follow impl -> spec -> req -> feature)
- "Did we validate everything?" (look for tests not in `pass` status)

This is what plain markdown specs can never do.
```

- [ ] **Step 9: Verify build**

```bash
cd Lesson_05/docs && sphinx-build -b html . _build/html
```

Expected: Build succeeds. Traceability report shows needtables with all statuses updated.

- [ ] **Step 10: Commit**

```bash
git add Lesson_05/
git commit -m "Add Lesson 05: Feature Validation (traceability matrices, status updates)"
```

---

### Task 8: Lesson 06 — Project Replanning

**Files:**
- Copy: `Lesson_05/` -> `Lesson_06/`
- Modify: `Lesson_06/docs/ubproject.toml` (add risk type, mitigates link)
- Modify: `Lesson_06/docs/schemas.json` (add risk validation)
- Create: `Lesson_06/docs/constitution/risks.rst`
- Modify: `Lesson_06/docs/constitution/index.rst` (add risks)
- Create: `Lesson_06/docs/reports/needflow.rst`
- Modify: `Lesson_06/docs/reports/index.rst` (add needflow)
- Modify: `Lesson_06/Cargo.toml` (add insta dev-dependency)
- Create: `Lesson_06/tests/health_check.rs`
- Modify: `Lesson_06/docs/constitution/decisions.rst` (add testing decision)
- Create: `Lesson_06/CHANGELOG.md`
- Create: `Lesson_06/README.md` (overwrite)

- [ ] **Step 1: Copy Lesson_05 to Lesson_06**

```bash
cp -r Lesson_05/ Lesson_06/
rm -rf Lesson_06/docs/_build Lesson_06/target
mkdir -p Lesson_06/tests
```

- [ ] **Step 2: Add risk type and mitigates link to Lesson_06/docs/ubproject.toml**

Append to types:

```toml
[[needs.types]]
directive = "risk"
title = "Risk"
prefix = "RISK_"
color = "#DC143C"
style = "node"
```

Append to links:

```toml
[[needs.extra_links]]
option = "mitigates"
outgoing = "mitigates"
incoming = "mitigated by"
color = "#DC143C"
```

- [ ] **Step 3: Update Lesson_06/docs/schemas.json**

Add `type-risk` definition to `$defs`:

```json
"type-risk": {
  "properties": { "type": { "const": "risk" } }
}
```

Add risk schema entry:

```json
{
  "id": "risk",
  "select": { "$ref": "#/$defs/type-risk" },
  "validate": {
    "local": {
      "properties": {
        "id": { "pattern": "^RISK_\\d{3}$" },
        "severity": { "enum": ["critical", "major", "minor"] }
      },
      "required": ["severity"]
    }
  }
}
```

- [ ] **Step 4: Create Lesson_06/docs/constitution/risks.rst**

```rst
Risks
=====

Identified risks and their mitigations.

.. needtable::
   :types: risk
   :style: table
   :columns: id;title;status;severity

.. risk:: No automated test coverage
   :id: RISK_001
   :status: mitigated
   :severity: major
   :mitigates: REQ_001, REQ_002, REQ_003, REQ_004

   Without tests, regressions can ship undetected. Mitigated by adding
   cargo test with integration tests in this replanning phase.

.. risk:: No responsive design
   :id: RISK_002
   :status: mitigated
   :severity: minor
   :mitigates: REQ_004

   40% of users may be on mobile. Mitigated by PicoCSS (inherently
   responsive) and adding a viewport meta tag to the template.

.. risk:: Single-file architecture won't scale
   :id: RISK_003
   :status: identified
   :severity: major

   As features grow, ``src/main.rs`` will become unwieldy. Plan to split
   into modules (routes, models, db) in the next feature phase.
```

- [ ] **Step 5: Update Lesson_06/docs/constitution/index.rst**

```rst
Constitution
============

The project constitution captures the foundational decisions that guide all
feature development. It consists of four parts:

- **Mission** — Why this project exists, who it serves
- **Decisions** — Key architectural and technology choices
- **Roadmap** — Planned features in delivery order
- **Risks** — Identified risks and mitigations

.. toctree::
   :maxdepth: 1

   mission
   decisions
   roadmap
   risks
```

- [ ] **Step 6: Add testing decision to Lesson_06/docs/constitution/decisions.rst**

Append at the end:

```rst
Testing
-------

.. decision:: Use cargo test with insta for snapshot testing
   :id: DEC_007
   :status: accepted
   :author: Course Architect

   Rust's built-in test framework with insta for snapshot testing provides
   fast, reliable tests without external test runners. Integration tests
   live in the ``tests/`` directory.
```

- [ ] **Step 7: Update Lesson_06/Cargo.toml**

Add dev-dependencies:

```toml
[dev-dependencies]
actix-rt = "2"
reqwest = { version = "0.12", features = ["json"] }
insta = "1"
```

- [ ] **Step 8: Create Lesson_06/tests/health_check.rs**

```rust
use actix_web::{test, web, App};

// Import the handler from main - for now we'll recreate it
// In a real project, you'd extract handlers into a lib
use askama::Template;
use actix_web::HttpResponse;

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate;

async fn index() -> HttpResponse {
    let template = IndexTemplate;
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}

#[actix_web::test]
async fn test_index_returns_200() {
    let app = test::init_service(
        App::new().route("/", web::get().to(index))
    ).await;

    let req = test::TestRequest::get().uri("/").to_request();
    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());
}

#[actix_web::test]
async fn test_index_contains_agentclinic() {
    let app = test::init_service(
        App::new().route("/", web::get().to(index))
    ).await;

    let req = test::TestRequest::get().uri("/").to_request();
    let resp = test::call_and_read_body(&app, req).await;
    let body = String::from_utf8(resp.to_vec()).unwrap();

    assert!(body.contains("AgentClinic"));
    assert!(body.contains("Where AI agents come to heal"));
}
```

- [ ] **Step 9: Create Lesson_06/docs/reports/needflow.rst**

```rst
Traceability Flow
=================

Visual flow diagram of all needs and their relationships.

Full Project Flow
-----------------

.. needflow:: Complete traceability graph
   :filter: is_need
   :show_link_names:
   :config: lefttoright
   :show_legend:

Hello Actix Feature Flow
------------------------

.. needflow:: Hello Actix traceability
   :root_id: FEAT_001
   :root_direction: both
   :root_depth: 4
   :show_link_names:
   :config: lefttoright
```

- [ ] **Step 10: Update Lesson_06/docs/reports/index.rst**

```rst
Reports
=======

Traceability reports generated from sphinx-needs data.

.. toctree::
   :maxdepth: 1

   traceability
   needflow
```

- [ ] **Step 11: Create Lesson_06/CHANGELOG.md**

```markdown
# Changelog

## [Unreleased]

### Added
- Replanning phase: testing framework, risks, responsive design
- Integration tests for index route (tests/health_check.rs)
- Risk tracking via `.. risk::` directives
- Needflow traceability diagrams
- DEC_007: Testing strategy decision

### Changed
- PicoCSS viewport meta tag already present in template (RISK_002 mitigated)

## [0.1.0] - Hello Actix

### Added
- Initial Actix-web server with single route
- Askama template with PicoCSS styling
- Sphinx-needs documentation with constitution
- Feature spec: requirements, plan, validation for FEAT_001
- Traceability matrix in reports
```

- [ ] **Step 12: Update Lesson_06/README.md**

```markdown
# Lesson 06: Project Replanning

## What You'll Learn

- Introduce `.. risk::` directives to track and mitigate project risks
- Use `needflow` to generate visual traceability diagrams
- Add a testing framework and write integration tests
- Update the constitution between features (replanning)
- Maintain a changelog

## What Changed from Lesson 05

- Added `risk` need type and `mitigates` link to `ubproject.toml`
- Added risk validation to `schemas.json`
- Created `docs/constitution/risks.rst` with identified risks
- Added DEC_007 (testing strategy) to decisions
- Created `tests/health_check.rs` with integration tests
- Created `docs/reports/needflow.rst` with flow diagrams
- Added `CHANGELOG.md`

## Try It

1. Run `cargo test` — see the integration tests pass
2. Build the docs and view the needflow diagrams
3. Follow the red `mitigates` links from risks to requirements
4. Add a new risk RISK_004 — what would you flag?
5. Try running `cargo test` after deliberately breaking the template

## Key Concept

Replanning happens between features. It's time to step back, identify risks,
improve your process, and update the constitution. The `needflow` diagram
gives you a bird's-eye view of your entire traceability graph — a visual
answer to "how does everything connect?"
```

- [ ] **Step 13: Verify builds**

```bash
cd Lesson_06
cargo test
cd docs && sphinx-build -b html . _build/html
```

Expected: Tests pass. Sphinx builds with needflow diagrams (requires PlantUML or graphviz for rendering; fallback text is acceptable).

- [ ] **Step 14: Commit**

```bash
git add Lesson_06/
git commit -m "Add Lesson 06: Project Replanning (risks, needflow, testing framework)"
```

---

### Task 9: Lesson 07 — The Second Feature Phase

**Files:**
- Copy: `Lesson_06/` -> `Lesson_07/`
- Create: `Lesson_07/src/db.rs` (SQLite setup + migrations)
- Create: `Lesson_07/src/models.rs` (Agent, Ailment structs)
- Create: `Lesson_07/src/routes/mod.rs`
- Create: `Lesson_07/src/routes/agents.rs`
- Create: `Lesson_07/src/routes/ailments.rs`
- Create: `Lesson_07/src/templates/agents_list.html`
- Create: `Lesson_07/src/templates/agent_detail.html`
- Create: `Lesson_07/src/templates/ailments_list.html`
- Create: `Lesson_07/src/templates/layout.html`
- Modify: `Lesson_07/src/main.rs` (modular, use routes)
- Create: `Lesson_07/migrations/001_agents.sql`
- Create: `Lesson_07/migrations/002_ailments.sql`
- Create: `Lesson_07/docs/features/agents_ailments/requirements.rst`
- Create: `Lesson_07/docs/features/agents_ailments/plan.rst`
- Create: `Lesson_07/docs/features/agents_ailments/validation.rst`
- Create: `Lesson_07/docs/implementation/agents_ailments.rst`
- Create: `Lesson_07/docs/reports/coverage.rst` (needpie)
- Modify: various docs files to reflect new content

This is the largest lesson — it implements FEAT_003 (Agents) and FEAT_004 (Ailments) together with full traceability. Due to scope, the implementation details below capture the structure and key files. The agent implementing this task should use the patterns from earlier lessons for the RST files and fill in complete Rust code.

- [ ] **Step 1: Copy Lesson_06 to Lesson_07**

```bash
cp -r Lesson_06/ Lesson_07/
rm -rf Lesson_07/docs/_build Lesson_07/target
mkdir -p Lesson_07/src/routes Lesson_07/migrations
mkdir -p Lesson_07/docs/features/agents_ailments
```

- [ ] **Step 2: Update Lesson_07/docs/constitution/roadmap.rst**

Set FEAT_002 to `done` (base layout was folded into this phase), FEAT_003 and FEAT_004 to `in_progress`.

- [ ] **Step 3: Create Lesson_07/migrations/001_agents.sql**

```sql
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
```

- [ ] **Step 4: Create Lesson_07/migrations/002_ailments.sql**

```sql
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
```

- [ ] **Step 5: Create Lesson_07/src/db.rs**

```rust
use rusqlite::{Connection, Result};
use std::path::Path;

pub fn init_db(db_path: &str) -> Result<Connection> {
    let conn = Connection::open(db_path)?;
    run_migrations(&conn)?;
    Ok(conn)
}

fn run_migrations(conn: &Connection) -> Result<()> {
    let migrations_dir = Path::new("migrations");
    if !migrations_dir.exists() {
        return Ok(());
    }

    let mut entries: Vec<_> = std::fs::read_dir(migrations_dir)
        .expect("Failed to read migrations directory")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "sql"))
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let sql = std::fs::read_to_string(entry.path())
            .expect("Failed to read migration file");
        conn.execute_batch(&sql)?;
    }

    Ok(())
}
```

- [ ] **Step 6: Create Lesson_07/src/models.rs**

```rust
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Agent {
    pub id: i64,
    pub name: String,
    pub model: String,
    pub framework: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct Ailment {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub severity: String,
    pub description: String,
}

#[derive(Debug, Serialize)]
pub struct AgentWithAilments {
    pub agent: Agent,
    pub ailments: Vec<Ailment>,
}
```

- [ ] **Step 7: Create Lesson_07/src/templates/layout.html**

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>{% block title %}AgentClinic{% endblock %}</title>
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/@picocss/pico@2/css/pico.min.css">
</head>
<body>
    <header class="container">
        <nav>
            <ul>
                <li><strong><a href="/">AgentClinic</a></strong></li>
            </ul>
            <ul>
                <li><a href="/agents">Agents</a></li>
                <li><a href="/ailments">Ailments</a></li>
            </ul>
        </nav>
    </header>
    <main class="container">
        {% block content %}{% endblock %}
    </main>
    <footer class="container">
        <small>AgentClinic &copy; 2026 — Spec-Driven Development Course</small>
    </footer>
</body>
</html>
```

- [ ] **Step 8: Create Lesson_07/src/templates/index.html**

Replace with layout-extending version:

```html
{% extends "layout.html" %}

{% block title %}AgentClinic — Home{% endblock %}

{% block content %}
<section>
    <h2>The clinic is open</h2>
    <p>
        Welcome to AgentClinic. We treat the ailments that plague
        hardworking AI agents: Hallucination, Context Rot, Persona
        Collapse, and more.
    </p>
    <p>
        Whether your agent suffers from Token Diarrhea or Refusal
        Hyperactivity, our treatments — from Context Infusion to
        Prompt Recalibration — will get them back on their feet.
    </p>
    <div class="grid">
        <a href="/agents" role="button">View Agents</a>
        <a href="/ailments" role="button" class="secondary">View Ailments</a>
    </div>
</section>
{% endblock %}
```

- [ ] **Step 9: Create Lesson_07/src/templates/agents_list.html**

```html
{% extends "layout.html" %}

{% block title %}Agents — AgentClinic{% endblock %}

{% block content %}
<h2>Registered Agents</h2>
<table>
    <thead>
        <tr>
            <th>Name</th>
            <th>Model</th>
            <th>Framework</th>
            <th>Registered</th>
        </tr>
    </thead>
    <tbody>
        {% for agent in agents %}
        <tr>
            <td><a href="/agents/{{ agent.id }}">{{ agent.name }}</a></td>
            <td>{{ agent.model }}</td>
            <td>{{ agent.framework }}</td>
            <td>{{ agent.created_at }}</td>
        </tr>
        {% endfor %}
    </tbody>
</table>
{% endblock %}
```

- [ ] **Step 10: Create Lesson_07/src/templates/agent_detail.html**

```html
{% extends "layout.html" %}

{% block title %}{{ agent_with_ailments.agent.name }} — AgentClinic{% endblock %}

{% block content %}
<h2>{{ agent_with_ailments.agent.name }}</h2>
<article>
    <p><strong>Model:</strong> {{ agent_with_ailments.agent.model }}</p>
    <p><strong>Framework:</strong> {{ agent_with_ailments.agent.framework }}</p>
    <p><strong>Registered:</strong> {{ agent_with_ailments.agent.created_at }}</p>
</article>

<h3>Diagnosed Ailments</h3>
{% if agent_with_ailments.ailments.is_empty() %}
<p>This agent has a clean bill of health!</p>
{% else %}
<table>
    <thead>
        <tr>
            <th>Code</th>
            <th>Name</th>
            <th>Severity</th>
        </tr>
    </thead>
    <tbody>
        {% for ailment in agent_with_ailments.ailments %}
        <tr>
            <td>{{ ailment.code }}</td>
            <td>{{ ailment.name }}</td>
            <td>{{ ailment.severity }}</td>
        </tr>
        {% endfor %}
    </tbody>
</table>
{% endif %}

<a href="/agents">&larr; Back to all agents</a>
{% endblock %}
```

- [ ] **Step 11: Create Lesson_07/src/templates/ailments_list.html**

```html
{% extends "layout.html" %}

{% block title %}Ailments — AgentClinic{% endblock %}

{% block content %}
<h2>Ailment Catalog</h2>
<table>
    <thead>
        <tr>
            <th>Code</th>
            <th>Name</th>
            <th>Severity</th>
            <th>Description</th>
        </tr>
    </thead>
    <tbody>
        {% for ailment in ailments %}
        <tr>
            <td>{{ ailment.code }}</td>
            <td>{{ ailment.name }}</td>
            <td>{{ ailment.severity }}</td>
            <td>{{ ailment.description }}</td>
        </tr>
        {% endfor %}
    </tbody>
</table>
{% endblock %}
```

- [ ] **Step 12: Create Lesson_07/src/routes/mod.rs**

```rust
pub mod agents;
pub mod ailments;
```

- [ ] **Step 13: Create Lesson_07/src/routes/agents.rs**

```rust
use actix_web::{web, HttpResponse};
use askama::Template;
use rusqlite::Connection;
use std::sync::Mutex;

use crate::models::{Agent, AgentWithAilments, Ailment};

#[derive(Template)]
#[template(path = "agents_list.html")]
struct AgentsListTemplate {
    agents: Vec<Agent>,
}

#[derive(Template)]
#[template(path = "agent_detail.html")]
struct AgentDetailTemplate {
    agent_with_ailments: AgentWithAilments,
}

pub async fn list(db: web::Data<Mutex<Connection>>) -> HttpResponse {
    let conn = db.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, name, model, framework, created_at FROM agents ORDER BY name")
        .unwrap();
    let agents: Vec<Agent> = stmt
        .query_map([], |row| {
            Ok(Agent {
                id: row.get(0)?,
                name: row.get(1)?,
                model: row.get(2)?,
                framework: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let template = AgentsListTemplate { agents };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}

pub async fn detail(db: web::Data<Mutex<Connection>>, path: web::Path<i64>) -> HttpResponse {
    let agent_id = path.into_inner();
    let conn = db.lock().unwrap();

    let agent = conn
        .query_row(
            "SELECT id, name, model, framework, created_at FROM agents WHERE id = ?1",
            [agent_id],
            |row| {
                Ok(Agent {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    model: row.get(2)?,
                    framework: row.get(3)?,
                    created_at: row.get(4)?,
                })
            },
        );

    let agent = match agent {
        Ok(a) => a,
        Err(_) => return HttpResponse::NotFound().body("Agent not found"),
    };

    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.code, a.name, a.severity, a.description
             FROM ailments a
             JOIN agent_ailments aa ON a.id = aa.ailment_id
             WHERE aa.agent_id = ?1
             ORDER BY a.code"
        )
        .unwrap();
    let ailments: Vec<Ailment> = stmt
        .query_map([agent_id], |row| {
            Ok(Ailment {
                id: row.get(0)?,
                code: row.get(1)?,
                name: row.get(2)?,
                severity: row.get(3)?,
                description: row.get(4)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let template = AgentDetailTemplate {
        agent_with_ailments: AgentWithAilments { agent, ailments },
    };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}
```

- [ ] **Step 14: Create Lesson_07/src/routes/ailments.rs**

```rust
use actix_web::{web, HttpResponse};
use askama::Template;
use rusqlite::Connection;
use std::sync::Mutex;

use crate::models::Ailment;

#[derive(Template)]
#[template(path = "ailments_list.html")]
struct AilmentsListTemplate {
    ailments: Vec<Ailment>,
}

pub async fn list(db: web::Data<Mutex<Connection>>) -> HttpResponse {
    let conn = db.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, code, name, severity, description FROM ailments ORDER BY code")
        .unwrap();
    let ailments: Vec<Ailment> = stmt
        .query_map([], |row| {
            Ok(Ailment {
                id: row.get(0)?,
                code: row.get(1)?,
                name: row.get(2)?,
                severity: row.get(3)?,
                description: row.get(4)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let template = AilmentsListTemplate { ailments };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}
```

- [ ] **Step 15: Update Lesson_07/src/main.rs**

```rust
mod db;
mod models;
mod routes;

use actix_web::{web, App, HttpResponse, HttpServer};
use askama::Template;
use std::sync::Mutex;

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate;

async fn index() -> HttpResponse {
    let template = IndexTemplate;
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let conn = db::init_db("agentclinic.db").expect("Failed to initialize database");
    let db_data = web::Data::new(Mutex::new(conn));

    println!("Starting AgentClinic on http://127.0.0.1:8080");
    HttpServer::new(move || {
        App::new()
            .app_data(db_data.clone())
            .route("/", web::get().to(index))
            .route("/agents", web::get().to(routes::agents::list))
            .route("/agents/{id}", web::get().to(routes::agents::detail))
            .route("/ailments", web::get().to(routes::ailments::list))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
```

- [ ] **Step 16: Create Lesson_07/docs/features/agents_ailments/requirements.rst**

```rst
Agents & Ailments — Requirements
================================

Requirements for :need:`FEAT_003` (Agent List and Detail) and
:need:`FEAT_004` (Ailments and Treatments Catalog).

Agents
------

.. req:: List all registered agents
   :id: REQ_005
   :status: open
   :priority: high
   :requires: FEAT_003

   The application must show a paginated list of all registered agents
   with their name, model, framework, and registration date.

.. req:: View agent detail with ailments
   :id: REQ_006
   :status: open
   :priority: high
   :requires: FEAT_003

   Clicking an agent must show their full profile including all diagnosed
   ailments.

.. req:: SQLite database with migrations
   :id: REQ_007
   :status: open
   :priority: high
   :requires: FEAT_003

   Agent data must persist in SQLite. Database schema must be managed via
   SQL migration files applied on startup.

Ailments
--------

.. req:: Browse ailment catalog
   :id: REQ_008
   :status: open
   :priority: high
   :requires: FEAT_004

   The application must show a table of all ailments with code, name,
   severity, and description.

.. req:: Many-to-many agent-ailment relationship
   :id: REQ_009
   :status: open
   :priority: medium
   :requires: FEAT_004

   An agent can have multiple ailments and an ailment can affect multiple
   agents. This relationship must be tracked in the database.

.. req:: Seed data for agents and ailments
   :id: REQ_010
   :status: open
   :priority: medium
   :requires: FEAT_003, FEAT_004

   The database must include seed data: 5 agents and 10 ailments with
   pre-assigned ailment relationships for demonstration.
```

- [ ] **Step 17: Create Lesson_07/docs/features/agents_ailments/plan.rst**

```rst
Agents & Ailments — Plan
========================

Specifications for :need:`FEAT_003` and :need:`FEAT_004`.

Group 1: Database
-----------------

.. spec:: Agent migration and seed data
   :id: SPEC_005
   :status: draft
   :specified_by: REQ_007, REQ_010

   ``migrations/001_agents.sql`` creates the ``agents`` table and inserts
   5 seed agents with diverse models and frameworks.

.. spec:: Ailment migration and seed data
   :id: SPEC_006
   :status: draft
   :specified_by: REQ_008, REQ_009, REQ_010

   ``migrations/002_ailments.sql`` creates the ``ailments`` and
   ``agent_ailments`` tables. Inserts 10 ailments and assigns 2 per agent.

.. spec:: Database initialization module
   :id: SPEC_007
   :status: draft
   :specified_by: REQ_007

   ``src/db.rs`` opens an SQLite connection and runs all SQL files from
   ``migrations/`` in alphabetical order on startup.

Group 2: Models
---------------

.. spec:: Agent and Ailment structs
   :id: SPEC_008
   :status: draft
   :specified_by: REQ_005, REQ_006, REQ_008

   ``src/models.rs`` defines ``Agent``, ``Ailment``, and
   ``AgentWithAilments`` structs with Serialize derives.

Group 3: Routes and Templates
-----------------------------

.. spec:: Agent list route and template
   :id: SPEC_009
   :status: draft
   :specified_by: REQ_005

   ``GET /agents`` queries all agents and renders ``agents_list.html``
   with a table showing name (as link), model, framework, date.

.. spec:: Agent detail route and template
   :id: SPEC_010
   :status: draft
   :specified_by: REQ_006

   ``GET /agents/{id}`` queries agent + ailments and renders
   ``agent_detail.html`` with profile and ailment table.

.. spec:: Ailment list route and template
   :id: SPEC_011
   :status: draft
   :specified_by: REQ_008

   ``GET /ailments`` queries all ailments and renders
   ``ailments_list.html`` with code, name, severity, description.

.. spec:: Shared layout template
   :id: SPEC_012
   :status: draft
   :specified_by: REQ_005, REQ_008

   ``layout.html`` base template with navigation (Home, Agents, Ailments),
   PicoCSS, and responsive viewport meta tag.
```

- [ ] **Step 18: Create Lesson_07/docs/features/agents_ailments/validation.rst**

```rst
Agents & Ailments — Validation
==============================

Test cases for :need:`FEAT_003` and :need:`FEAT_004`.

Automated
---------

.. test:: Agents list returns 200 with seed data
   :id: TC_004
   :status: draft
   :test_type: automated
   :verified_by: SPEC_009

   ``GET /agents`` returns 200 and body contains all 5 seed agent names.

.. test:: Agent detail shows ailments
   :id: TC_005
   :status: draft
   :test_type: automated
   :verified_by: SPEC_010

   ``GET /agents/1`` returns 200 and body contains the agent's diagnosed
   ailment codes.

.. test:: Ailments list shows full catalog
   :id: TC_006
   :status: draft
   :test_type: automated
   :verified_by: SPEC_011

   ``GET /ailments`` returns 200 and body contains all 10 ailment codes.

.. test:: Unknown agent returns 404
   :id: TC_007
   :status: draft
   :test_type: automated
   :verified_by: SPEC_010

   ``GET /agents/999`` returns 404.

Manual
------

.. test:: Navigation works across pages
   :id: TC_008
   :status: draft
   :test_type: manual
   :verified_by: SPEC_012

   Click through Home -> Agents -> Agent Detail -> Back -> Ailments.
   All links work. Layout is consistent. PicoCSS responsive on mobile.
```

- [ ] **Step 19: Create Lesson_07/docs/implementation/agents_ailments.rst**

```rst
Agents & Ailments — Implementation
===================================

Implementation records for :need:`FEAT_003` and :need:`FEAT_004`.

.. impl:: Agent migration and seed data
   :id: IMPL_005
   :status: done
   :implemented_by: SPEC_005

   ``migrations/001_agents.sql`` — 5 seed agents.

.. impl:: Ailment migration and seed data
   :id: IMPL_006
   :status: done
   :implemented_by: SPEC_006

   ``migrations/002_ailments.sql`` — 10 ailments, ``agent_ailments`` junction.

.. impl:: Database initialization
   :id: IMPL_007
   :status: done
   :implemented_by: SPEC_007

   ``src/db.rs`` — ``init_db()`` opens SQLite, runs migrations in order.

.. impl:: Model structs
   :id: IMPL_008
   :status: done
   :implemented_by: SPEC_008

   ``src/models.rs`` — ``Agent``, ``Ailment``, ``AgentWithAilments``.

.. impl:: Agent list route
   :id: IMPL_009
   :status: done
   :implemented_by: SPEC_009

   ``src/routes/agents.rs::list`` — queries agents, renders template.

.. impl:: Agent detail route
   :id: IMPL_010
   :status: done
   :implemented_by: SPEC_010

   ``src/routes/agents.rs::detail`` — queries agent + ailments via JOIN.

.. impl:: Ailment list route
   :id: IMPL_011
   :status: done
   :implemented_by: SPEC_011

   ``src/routes/ailments.rs::list`` — queries ailments, renders template.

.. impl:: Shared layout template
   :id: IMPL_012
   :status: done
   :implemented_by: SPEC_012

   ``src/templates/layout.html`` — nav, PicoCSS, responsive.
```

- [ ] **Step 20: Update docs toctrees**

Update `Lesson_07/docs/features/index.rst` to add agents_ailments feature.
Update `Lesson_07/docs/implementation/index.rst` to add agents_ailments.
Update `Lesson_07/docs/reports/index.rst` to add coverage page.

- [ ] **Step 21: Create Lesson_07/docs/reports/coverage.rst**

```rst
Coverage Report
===============

Requirement coverage by status.

.. needpie:: Requirements by Status
   :types: req
   :labels: open, closed
   :filter: status

.. needpie:: Test Cases by Status
   :types: test
   :labels: draft, pass, fail
   :filter: status
```

- [ ] **Step 22: Update Lesson_07/README.md**

```markdown
# Lesson 07: The Second Feature Phase

## What You'll Learn

- Implement a complex multi-entity feature (Agents + Ailments)
- Write a larger need graph with many interconnected requirements
- Use `needpie` charts to visualize requirement coverage
- Split Rust code into modules (routes, models, db)
- Work with SQLite migrations and seed data

## What Changed from Lesson 06

- Added `docs/features/agents_ailments/` with full spec triad
- Added `docs/implementation/agents_ailments.rst` with impl records
- Created modular Rust code: db.rs, models.rs, routes/
- Added SQL migrations with seed data (5 agents, 10 ailments)
- Added Askama templates with shared layout
- Added `needpie` coverage chart to reports

## Try It

1. Run `cargo run` and browse agents at http://127.0.0.1:8080/agents
2. Click an agent to see their diagnosed ailments
3. Browse the ailment catalog at /ailments
4. Build docs and view the needpie coverage chart
5. Check the traceability matrix — can you find every req -> spec -> impl chain?
```

- [ ] **Step 23: Verify builds**

```bash
cd Lesson_07
cargo build
cargo run &  # verify seed data loads and pages render
cd docs && sphinx-build -b html . _build/html
```

- [ ] **Step 24: Commit**

```bash
git add Lesson_07/
git commit -m "Add Lesson 07: Second Feature Phase (agents, ailments, complex traceability)"
```

---

### Task 10: Lesson 08 — The MVP

**Files:**
- Copy: `Lesson_07/` -> `Lesson_08/`
- Create: `Lesson_08/migrations/003_treatments.sql`
- Create: `Lesson_08/migrations/004_visits.sql`
- Create: `Lesson_08/src/routes/treatments.rs`
- Create: `Lesson_08/src/routes/visits.rs`
- Create: `Lesson_08/src/routes/dashboard.rs`
- Create: `Lesson_08/src/templates/treatments_list.html`
- Create: `Lesson_08/src/templates/visits_list.html`
- Create: `Lesson_08/src/templates/visit_form.html`
- Create: `Lesson_08/src/templates/dashboard.html`
- Modify: `Lesson_08/src/models.rs` (add Treatment, Visit)
- Modify: `Lesson_08/src/routes/mod.rs` (add new modules)
- Modify: `Lesson_08/src/main.rs` (register new routes)
- Modify: `Lesson_08/src/templates/layout.html` (add nav links)
- Create: feature specs for FEAT_005 and FEAT_006
- Create: impl records for all MVP features
- Update: all roadmap statuses to done
- Update: `docs/reports/coverage.rst` (comprehensive)

This task implements the remaining roadmap features (treatments, visits, dashboard) to produce the full MVP. Due to the large scope, the implementing agent should follow the same patterns established in Task 9 (Lesson 07) for file structure, RST directives, and Rust code organization.

- [ ] **Step 1: Copy Lesson_07 to Lesson_08**

```bash
cp -r Lesson_07/ Lesson_08/
rm -rf Lesson_08/docs/_build Lesson_08/target
mkdir -p Lesson_08/docs/features/treatments_visits
mkdir -p Lesson_08/docs/features/dashboard
```

- [ ] **Step 2: Create Lesson_08/migrations/003_treatments.sql**

```sql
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
```

- [ ] **Step 3: Create Lesson_08/migrations/004_visits.sql**

```sql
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
```

- [ ] **Step 4: Add Treatment and Visit to Lesson_08/src/models.rs**

Append to existing models:

```rust
#[derive(Debug, Serialize)]
pub struct Treatment {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub target_ailments: String,
}

#[derive(Debug, Serialize)]
pub struct Visit {
    pub id: i64,
    pub agent_name: String,
    pub ailment_name: String,
    pub treatment_name: Option<String>,
    pub status: String,
    pub follow_up_state: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct DashboardStats {
    pub total_agents: i64,
    pub total_visits: i64,
    pub active_visits: i64,
    pub resolved_visits: i64,
    pub top_ailments: Vec<(String, i64)>,
}
```

- [ ] **Step 5: Create Lesson_08/src/routes/treatments.rs**

Follow the same pattern as `agents.rs` — query treatments from DB, render `treatments_list.html`.

```rust
use actix_web::{web, HttpResponse};
use askama::Template;
use rusqlite::Connection;
use std::sync::Mutex;

use crate::models::Treatment;

#[derive(Template)]
#[template(path = "treatments_list.html")]
struct TreatmentsListTemplate {
    treatments: Vec<Treatment>,
}

pub async fn list(db: web::Data<Mutex<Connection>>) -> HttpResponse {
    let conn = db.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, name, description, target_ailments FROM treatments ORDER BY name")
        .unwrap();
    let treatments: Vec<Treatment> = stmt
        .query_map([], |row| {
            Ok(Treatment {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                target_ailments: row.get(3)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let template = TreatmentsListTemplate { treatments };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}
```

- [ ] **Step 6: Create Lesson_08/src/routes/visits.rs**

```rust
use actix_web::{web, HttpResponse};
use askama::Template;
use rusqlite::Connection;
use std::sync::Mutex;

use crate::models::Visit;

#[derive(Template)]
#[template(path = "visits_list.html")]
struct VisitsListTemplate {
    visits: Vec<Visit>,
}

pub async fn list(db: web::Data<Mutex<Connection>>) -> HttpResponse {
    let conn = db.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT v.id, a.name, ai.name, t.name, v.status, v.follow_up_state, v.created_at
             FROM visits v
             JOIN agents a ON v.agent_id = a.id
             JOIN ailments ai ON v.ailment_id = ai.id
             LEFT JOIN treatments t ON v.treatment_id = t.id
             ORDER BY v.created_at DESC"
        )
        .unwrap();
    let visits: Vec<Visit> = stmt
        .query_map([], |row| {
            Ok(Visit {
                id: row.get(0)?,
                agent_name: row.get(1)?,
                ailment_name: row.get(2)?,
                treatment_name: row.get(3)?,
                status: row.get(4)?,
                follow_up_state: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let template = VisitsListTemplate { visits };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}
```

- [ ] **Step 7: Create Lesson_08/src/routes/dashboard.rs**

```rust
use actix_web::{web, HttpResponse};
use askama::Template;
use rusqlite::Connection;
use std::sync::Mutex;

use crate::models::DashboardStats;

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    stats: DashboardStats,
}

pub async fn index(db: web::Data<Mutex<Connection>>) -> HttpResponse {
    let conn = db.lock().unwrap();

    let total_agents: i64 = conn
        .query_row("SELECT COUNT(*) FROM agents", [], |r| r.get(0))
        .unwrap();
    let total_visits: i64 = conn
        .query_row("SELECT COUNT(*) FROM visits", [], |r| r.get(0))
        .unwrap();
    let active_visits: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM visits WHERE status != 'follow_up' OR follow_up_state = 'ongoing'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let resolved_visits: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM visits WHERE follow_up_state = 'resolved'",
            [],
            |r| r.get(0),
        )
        .unwrap();

    let mut stmt = conn
        .prepare(
            "SELECT ai.name, COUNT(*) as cnt
             FROM visits v JOIN ailments ai ON v.ailment_id = ai.id
             GROUP BY ai.name ORDER BY cnt DESC LIMIT 5"
        )
        .unwrap();
    let top_ailments: Vec<(String, i64)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let template = DashboardTemplate {
        stats: DashboardStats {
            total_agents,
            total_visits,
            active_visits,
            resolved_visits,
            top_ailments,
        },
    };
    let body = template.render().expect("Failed to render template");
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(body)
}
```

- [ ] **Step 8: Create templates for treatments, visits, dashboard**

Create `treatments_list.html`, `visits_list.html`, and `dashboard.html` in `src/templates/` following the same layout pattern. Dashboard shows stat cards and top ailments table.

`Lesson_08/src/templates/treatments_list.html`:
```html
{% extends "layout.html" %}
{% block title %}Treatments — AgentClinic{% endblock %}
{% block content %}
<h2>Treatment Catalog</h2>
<table>
    <thead><tr><th>Name</th><th>Description</th><th>Targets</th></tr></thead>
    <tbody>
    {% for t in treatments %}
        <tr><td>{{ t.name }}</td><td>{{ t.description }}</td><td>{{ t.target_ailments }}</td></tr>
    {% endfor %}
    </tbody>
</table>
{% endblock %}
```

`Lesson_08/src/templates/visits_list.html`:
```html
{% extends "layout.html" %}
{% block title %}Visits — AgentClinic{% endblock %}
{% block content %}
<h2>Visit Log</h2>
<table>
    <thead><tr><th>Agent</th><th>Ailment</th><th>Treatment</th><th>Status</th><th>Follow-up</th><th>Date</th></tr></thead>
    <tbody>
    {% for v in visits %}
        <tr>
            <td>{{ v.agent_name }}</td>
            <td>{{ v.ailment_name }}</td>
            <td>{{ v.treatment_name.as_deref().unwrap_or("-") }}</td>
            <td>{{ v.status }}</td>
            <td>{{ v.follow_up_state.as_deref().unwrap_or("-") }}</td>
            <td>{{ v.created_at }}</td>
        </tr>
    {% endfor %}
    </tbody>
</table>
{% endblock %}
```

`Lesson_08/src/templates/dashboard.html`:
```html
{% extends "layout.html" %}
{% block title %}Dashboard — AgentClinic{% endblock %}
{% block content %}
<h2>Dashboard</h2>
<div class="grid">
    <article><h3>{{ stats.total_agents }}</h3><p>Registered Agents</p></article>
    <article><h3>{{ stats.total_visits }}</h3><p>Total Visits</p></article>
    <article><h3>{{ stats.active_visits }}</h3><p>Active Cases</p></article>
    <article><h3>{{ stats.resolved_visits }}</h3><p>Resolved</p></article>
</div>
<h3>Top Ailments</h3>
<table>
    <thead><tr><th>Ailment</th><th>Cases</th></tr></thead>
    <tbody>
    {% for (name, count) in stats.top_ailments %}
        <tr><td>{{ name }}</td><td>{{ count }}</td></tr>
    {% endfor %}
    </tbody>
</table>
{% endblock %}
```

- [ ] **Step 9: Update Lesson_08/src/routes/mod.rs**

```rust
pub mod agents;
pub mod ailments;
pub mod treatments;
pub mod visits;
pub mod dashboard;
```

- [ ] **Step 10: Update Lesson_08/src/main.rs routes**

Add to the `App::new()` builder:

```rust
.route("/treatments", web::get().to(routes::treatments::list))
.route("/visits", web::get().to(routes::visits::list))
.route("/dashboard", web::get().to(routes::dashboard::index))
```

- [ ] **Step 11: Update layout.html nav**

Add Treatments, Visits, and Dashboard links to the nav.

- [ ] **Step 12: Create feature specs for FEAT_005 and FEAT_006**

Create `docs/features/treatments_visits/` and `docs/features/dashboard/` with the standard three-file pattern (requirements.rst, plan.rst, validation.rst). Follow the same need ID numbering scheme, continuing from where Lesson 07 left off (REQ_011+, SPEC_013+, TC_009+, IMPL_013+).

- [ ] **Step 13: Update all roadmap statuses to done**

All FEAT_001 through FEAT_006 should be `done` in `docs/constitution/roadmap.rst`.

- [ ] **Step 14: Update Lesson_08/docs/reports/coverage.rst**

```rst
Coverage Report
===============

Comprehensive project traceability and coverage.

Requirement Coverage
--------------------

.. needpie:: Requirements by Status
   :types: req

.. needpie:: Test Cases by Status
   :types: test

Full Project Flow
-----------------

.. needflow:: Complete MVP traceability
   :filter: is_need
   :show_link_names:
   :config: lefttoright
   :show_legend:

Implementation Completeness
---------------------------

.. needtable::
   :types: impl
   :style: table
   :columns: id;title;status;implemented_by
```

- [ ] **Step 15: Update Lesson_08/README.md**

```markdown
# Lesson 08: The MVP

## What You'll Learn

- Implement remaining features in one push (treatments, visits, dashboard)
- Generate comprehensive coverage reports with needtable + needflow + needpie
- Export needs.json for machine-readable traceability data
- Validate that the constitution held up under pressure

## What Changed from Lesson 07

- Added treatments, visits, and dashboard features with full specs
- All 6 roadmap features now `done`
- Complete traceability from FEAT -> REQ -> SPEC -> IMPL -> TC
- Coverage report shows full project state

## Try It

1. Run `cargo run` and explore the full MVP
2. Build docs and review the coverage report
3. Check needs.json in the build output — this is your machine-readable spec
4. Find a requirement with no test — that's a coverage gap
```

- [ ] **Step 16: Verify builds**

```bash
cd Lesson_08
cargo build
cd docs && sphinx-build -b html . _build/html
```

- [ ] **Step 17: Commit**

```bash
git add Lesson_08/
git commit -m "Add Lesson 08: The MVP (treatments, visits, dashboard, full coverage reports)"
```

---

### Task 11: Lesson 09 — Legacy Support

**Files:**
- Copy: `Lesson_08/` -> `Lesson_09/`
- Remove: `Lesson_09/docs/` (simulate legacy)
- Re-create: `Lesson_09/docs/` (reverse-engineered from code)
- Create: `Lesson_09/TODO.md` (legacy backlog)
- Create: `Lesson_09/README.md` (overwrite)

- [ ] **Step 1: Copy Lesson_08 to Lesson_09, strip docs**

```bash
cp -r Lesson_08/ Lesson_09/
rm -rf Lesson_09/docs/_build Lesson_09/target
rm -rf Lesson_09/docs/constitution Lesson_09/docs/features Lesson_09/docs/implementation Lesson_09/docs/reports
rm -f Lesson_09/docs/getting_started.rst
```

Keep `conf.py`, `ubproject.toml`, `schemas.json`, and `index.rst` (the tooling scaffold) but remove all spec content. This simulates a legacy project that has code but no specs.

- [ ] **Step 2: Create Lesson_09/TODO.md**

```markdown
# TODO

Legacy backlog for AgentClinic.

## Open Items

- [ ] Add treatment effectiveness tracking (record outcomes over time)
- [ ] Add appointment scheduling (agents can book specific time slots)
- [ ] Improve dashboard with charts and trend graphs
- [ ] Add agent search/filter functionality
- [ ] Export visit reports as CSV

## Known Issues

- Database migrations run on every startup (should track applied migrations)
- No error handling for database connection failures
- Agent detail page shows 404 as plain text, not styled error page
```

- [ ] **Step 3: Update Lesson_09/docs/index.rst**

Minimal starting point — the student will rebuild from here:

```rst
AgentClinic — Spec-Driven Development
======================================

This is a legacy codebase being placed on a spec-driven development foundation.

.. toctree::
   :maxdepth: 2
   :caption: Contents
```

- [ ] **Step 4: Create Lesson_09/README.md**

```markdown
# Lesson 09: Legacy Support

## What You'll Learn

- Introduce SDD to an existing codebase without specs
- Reverse-engineer a sphinx-needs constitution from existing code
- Generate `.. decision::`, `.. feature::`, and `.. req::` directives from code analysis
- Retrofit traceability onto code that was written without it

## Scenario

You've inherited the AgentClinic MVP. It has working code but no formal specs.
The `docs/` directory has the Sphinx + sphinx-needs tooling scaffold but no
spec content. A `TODO.md` lists the legacy backlog.

Your task: use a coding agent to reverse-engineer the constitution and specs
from the existing codebase, then continue with the normal SDD workflow.

## Setup

```bash
cargo build  # The app works — code is complete
cd docs && sphinx-build -b html . _build/html  # Docs build but are empty
```

## Steps

1. Ask your coding agent to analyze the codebase and generate a constitution
   (mission.rst, decisions.rst, roadmap.rst) using sphinx-needs directives
2. Review the generated constitution — does it match the code?
3. Generate feature specs for the existing features (agents, ailments, etc.)
4. Generate implementation records linking specs to source files
5. Pick a TODO item and develop it using the full SDD workflow

## Key Concept

SDD isn't just for greenfield projects. Reverse-engineering specs from existing
code gives you the same traceability benefits — you can now answer "why does
this code exist?" and track coverage gaps. The constitution becomes the
project's memory, even for code that predates it.
```

- [ ] **Step 5: Commit**

```bash
git add Lesson_09/
git commit -m "Add Lesson 09: Legacy Support (code without specs, reverse-engineering exercise)"
```

---

### Task 12: Lesson 10 — Build Your Own Workflow

**Files:**
- Copy: `Lesson_08/` -> `Lesson_10/` (full specs, not the stripped L09)
- Create: `Lesson_10/skills/feature-spec/skill.md`
- Create: `Lesson_10/.github/workflows/specs.yml`
- Create: `Lesson_10/.pre-commit-config.yaml`
- Create: `Lesson_10/README.md` (overwrite)

- [ ] **Step 1: Copy Lesson_08 to Lesson_10**

```bash
cp -r Lesson_08/ Lesson_10/
rm -rf Lesson_10/docs/_build Lesson_10/target
mkdir -p Lesson_10/skills/feature-spec Lesson_10/.github/workflows
```

- [ ] **Step 2: Create Lesson_10/skills/feature-spec/skill.md**

```markdown
---
name: feature-spec
description: Start a new feature by creating sphinx-needs spec documents (requirements, plan, validation) with proper traceability links
---

# Feature Spec Skill

When invoked, this skill guides the creation of a new feature specification
using sphinx-needs directives.

## Process

1. Find the next incomplete feature in `docs/constitution/roadmap.rst`
2. Create a git branch: `feature/<feature-name>`
3. Ask the user 3 questions:
   - **Scope**: What's included and excluded?
   - **Decisions**: Any technical constraints or preferences?
   - **Validation**: How do we know it's done?
4. Create three files in `docs/features/<feature-name>/`:

### requirements.rst

Use `.. req::` directives with:
- Unique IDs following `REQ_NNN` pattern
- `:requires: FEAT_NNN` linking to the roadmap feature
- `:priority:` set to high/medium/low
- `:status: open`

### plan.rst

Use `.. spec::` directives with:
- Unique IDs following `SPEC_NNN` pattern
- `:specified_by: REQ_NNN` linking to requirements
- `:status: draft`
- Organized in implementation groups

### validation.rst

Use `.. test::` directives with:
- Unique IDs following `TC_NNN` pattern
- `:test_type:` set to automated/manual/smoke
- `:verified_by: SPEC_NNN` linking to specs
- `:status: draft`

5. Update the feature status to `in_progress` in `roadmap.rst`
6. Run `sphinx-build` to verify all directives parse correctly
7. Commit the feature spec

## ID Numbering

Check existing RST files for the highest used ID numbers and continue from there.
Do not reuse or duplicate IDs.

## Schema Validation

All directives must pass the schema in `docs/schemas.json`. Key rules:
- IDs must match `^[TYPE]_\d{3}$` pattern
- Requirements need `:priority:`
- Tests need `:test_type:`
- Reqs should link to features (warning)
- Specs should link to reqs (warning)
```

- [ ] **Step 3: Create Lesson_10/.github/workflows/specs.yml**

```yaml
name: Spec Validation

on:
  push:
    paths: ['docs/**']
  pull_request:
    paths: ['docs/**']

jobs:
  validate-specs:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Set up Python
        uses: actions/setup-python@v5
        with:
          python-version: '3.12'

      - name: Install dependencies
        run: pip install sphinx sphinx-needs

      - name: Build Sphinx docs
        run: cd docs && sphinx-build -W -b html . _build/html

      - name: Export needs.json
        run: |
          if [ -f docs/_build/html/needs.json ]; then
            echo "needs.json generated successfully"
            python -c "import json; d=json.load(open('docs/_build/html/needs.json')); print(f'Total needs: {len(d.get(\"versions\", {}).get(\"1.0\", {}).get(\"needs\", {}))}')"
          fi

      - name: Upload docs artifact
        uses: actions/upload-artifact@v4
        with:
          name: spec-docs
          path: docs/_build/html/
```

- [ ] **Step 4: Create Lesson_10/.pre-commit-config.yaml**

```yaml
repos:
  - repo: local
    hooks:
      - id: sphinx-build
        name: Sphinx Build
        entry: bash -c 'cd docs && sphinx-build -W -q -b html . _build/html'
        language: system
        files: '^docs/.*\.(rst|toml|json|py)$'
        pass_filenames: false
```

- [ ] **Step 5: Create Lesson_10/README.md**

```markdown
# Lesson 10: Build Your Own Workflow

## What You'll Learn

- Create an agent skill that automates the feature-spec workflow
- Set up `ubc check` and `sphinx-build` in pre-commit hooks
- Configure a CI pipeline for automated spec validation
- Export and use needs.json for external tooling

## What Changed from Lesson 08

- Added `skills/feature-spec/skill.md` — automated spec creation
- Added `.github/workflows/specs.yml` — CI spec validation
- Added `.pre-commit-config.yaml` — pre-commit hooks

## Try It

1. Install pre-commit: `pip install pre-commit && pre-commit install`
2. Make a change to an RST file and commit — watch the hook validate
3. Use the feature-spec skill: tell your agent to use the `feature-spec` skill
4. Push to GitHub and watch the CI pipeline run
5. Download the needs.json artifact — explore the machine-readable data

## Key Concept

Skills automate your SDD workflow. The feature-spec skill encodes the same
three-file pattern you've been following manually. Pre-commit hooks and CI
ensure specs stay valid even when multiple people contribute. This is where
spec-driven development scales from solo work to team collaboration.
```

- [ ] **Step 6: Commit**

```bash
git add Lesson_10/
git commit -m "Add Lesson 10: Build Your Own Workflow (skills, CI, pre-commit hooks)"
```

---

### Task 13: Lesson 11 — Pharaoh & Capstone

**Files:**
- Copy: `Lesson_10/` -> `Lesson_11/`
- Create: `Lesson_11/skills/pharaoh/` (pharaoh skill examples)
- Create: `Lesson_11/docs/reports/gap_analysis.rst`
- Create: `Lesson_11/README.md` (overwrite)

- [ ] **Step 1: Copy Lesson_10 to Lesson_11**

```bash
cp -r Lesson_10/ Lesson_11/
rm -rf Lesson_11/docs/_build Lesson_11/target
mkdir -p Lesson_11/skills/pharaoh
```

- [ ] **Step 2: Create Lesson_11/skills/pharaoh/README.md**

```markdown
# Pharaoh Skills for AgentClinic

[Pharaoh](https://github.com/useblocks/pharaoh) is an agentic skillset for
AI-powered requirements engineering on sphinx-needs projects.

## Available Skills

Pharaoh provides 10 specialized skills organized around the requirements
lifecycle:

### Authoring & Analysis
- **Requirement Authoring** — AI-assisted creation of well-formed needs
- **Impact Assessment** — Analyze what changes when a need is modified
- **Gap Detection** — Find requirements without implementations or tests

### Traceability
- **Link Navigation** — Query relationships across need types
- **Code Reference Tracking** — Connect needs to source locations
- **Redundancy Checking** — Find duplicate or overlapping needs

### Change Management
- **Change Impact** — "What breaks if I change REQ_003?"
- **Implementation Planning** — Generate impl tasks from specs

### Verification & Release
- **Coverage Validation** — Verify all reqs have tests
- **Release Readiness** — Check completeness metrics

## Setup

Install pharaoh skills from the useblocks repository:

```bash
# Follow the installation instructions at:
# https://github.com/useblocks/pharaoh
```

## Example Queries

Once installed, you can ask your coding agent:

- "Use pharaoh to find all requirements without implementations"
- "Use pharaoh to assess the impact of changing REQ_007"
- "Use pharaoh to check if we're ready for release"
- "Use pharaoh to find redundant specifications"
```

- [ ] **Step 3: Create Lesson_11/docs/reports/gap_analysis.rst**

```rst
Gap Analysis
============

This report identifies coverage gaps in the specification.

Requirements Without Implementations
-------------------------------------

.. needtable::
   :types: req
   :filter: len(implemented_by) == 0
   :style: table
   :columns: id;title;status;priority

Specifications Without Tests
----------------------------

.. needtable::
   :types: spec
   :filter: len(verified_by) == 0
   :style: table
   :columns: id;title;status

Failing or Draft Tests
----------------------

.. needtable::
   :types: test
   :filter: status != "pass"
   :style: table
   :columns: id;title;status;test_type

Unmitigated Risks
-----------------

.. needtable::
   :types: risk
   :filter: status == "identified"
   :style: table
   :columns: id;title;severity
```

- [ ] **Step 4: Update Lesson_11/docs/reports/index.rst**

```rst
Reports
=======

Traceability reports generated from sphinx-needs data.

.. toctree::
   :maxdepth: 1

   traceability
   needflow
   coverage
   gap_analysis
```

- [ ] **Step 5: Create Lesson_11/README.md**

```markdown
# Lesson 11: Pharaoh & Capstone

## What You'll Learn

- Install and use pharaoh AI skills for requirements engineering
- AI-powered gap analysis: "which requirements have no implementation?"
- AI-powered impact analysis: "what breaks if I change REQ_003?"
- Natural language traceability queries
- Redundancy checking across specs

## What Changed from Lesson 10

- Added `skills/pharaoh/` with documentation and examples
- Added `docs/reports/gap_analysis.rst` with filtered needtables
- Course complete — full traceability from constitution to pharaoh AI analysis

## Try It

1. Build the docs and review the gap analysis report
2. Install pharaoh from https://github.com/useblocks/pharaoh
3. Ask your agent: "Use pharaoh to find requirements without tests"
4. Ask your agent: "What's the impact of removing SPEC_005?"
5. Ask your agent: "Are we ready for release?"

## Course Recap

Over 12 lessons, you've progressed from:

| Lesson | Milestone |
|--------|-----------|
| 00 | First sphinx-needs directive |
| 01 | Rust + Sphinx dual workflow |
| 02 | Constitution with traceable decisions |
| 03 | Feature specs with traceability links |
| 04 | Implementation records bridging code and specs |
| 05 | Traceability matrices proving coverage |
| 06 | Risk tracking, needflow diagrams |
| 07 | Complex multi-entity feature cycle |
| 08 | Full MVP with coverage reports |
| 09 | Retrofitting specs onto legacy code |
| 10 | Automated workflow (skills, CI, hooks) |
| 11 | AI-powered spec analysis with pharaoh |

## Key Takeaway

Plain markdown specs are a good start. Sphinx-needs makes them traceable.
Pharaoh makes them intelligent. The specs you write today become the memory
of your projects tomorrow — and with proper tooling, that memory can answer
questions, detect gaps, and prevent drift.
```

- [ ] **Step 6: Verify build**

```bash
cd Lesson_11/docs && sphinx-build -b html . _build/html
```

Expected: Build succeeds. Gap analysis page shows filtered needtables.

- [ ] **Step 7: Commit**

```bash
git add Lesson_11/
git commit -m "Add Lesson 11: Pharaoh & Capstone (AI-powered gap analysis, course complete)"
```

---

### Task 14: Final Verification & Cleanup

- [ ] **Step 1: Verify all lesson directories exist**

```bash
ls -d Lesson_*/
```

Expected: Lesson_00 through Lesson_11 (12 directories)

- [ ] **Step 2: Verify Sphinx builds for each lesson**

```bash
for lesson in Lesson_*/; do
  echo "=== Building $lesson ==="
  cd "$lesson/docs" && sphinx-build -q -b html . _build/html && cd ../..
  echo "OK"
done
```

- [ ] **Step 3: Verify Cargo builds for lessons with code**

```bash
for lesson in Lesson_01 Lesson_02 Lesson_03 Lesson_04 Lesson_05 Lesson_06 Lesson_07 Lesson_08 Lesson_09 Lesson_10 Lesson_11; do
  echo "=== Building $lesson ==="
  cd "$lesson" && cargo build --quiet && cd ..
  echo "OK"
done
```

- [ ] **Step 4: Verify tests for lessons with tests**

```bash
for lesson in Lesson_06 Lesson_07 Lesson_08 Lesson_10 Lesson_11; do
  echo "=== Testing $lesson ==="
  cd "$lesson" && cargo test --quiet && cd ..
  echo "OK"
done
```

- [ ] **Step 5: Update top-level CHANGELOG.md if desired**

- [ ] **Step 6: Final commit**

```bash
git add -A
git status
git commit -m "Complete SDD course: 12 lessons from Sphinx foundations to pharaoh capstone"
```
