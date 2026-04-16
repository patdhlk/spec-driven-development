# Spec-Driven Development Course Design

## Overview

A 12-lesson course (00-11) teaching spec-driven development through building **AgentClinic** (a whimsical AI agent health clinic) in Rust, with formally traceable specifications using sphinx-needs.

This course mirrors the structure of the original DeepLearning.AI / JetBrains spec-driven development course by Paul Everitt, but replaces plain markdown specs with sphinx-needs RST documents and the TypeScript/Hono stack with Rust/Actix-web.

### Target Audience

Developers familiar with markdown but new to Sphinx. Lesson 00 provides an RST/Sphinx crash course. The course appeals to:

- Automotive and embedded engineers (Rust adoption, sphinx-needs is popular in automotive)
- General software developers who want traceable specs

### Key Value Proposition

The original course teaches spec-driven development with markdown files. This version elevates the concept:

- Specs gain unique IDs, typed relationships, status tracking, and schema validation
- Traceability is enforced by tooling, not just convention
- AI-powered spec analysis (pharaoh) as capstone

---

## Tech Stack

### Specification Tooling

| Tool | Purpose |
|------|---------|
| Sphinx | Documentation build system |
| sphinx-needs | Requirements/spec management as RST directives |
| ubproject.toml | Centralized sphinx-needs configuration |
| schemas.json | JSON Schema validation for need objects |
| ubcode / ubc | IDE extension + CLI for validation and querying |
| Pharaoh | AI agentic skills for requirements engineering (capstone) |

### Application Stack

| Layer | Technology | Rationale |
|-------|-----------|-----------|
| Language | Rust | Target audience (automotive/embedded), compiler enforces spec intent |
| Web framework | Actix-web | Mature, high performance |
| Templating | Askama | Compile-time checked templates, SSR, no JS bundle |
| Styling | PicoCSS | No build step, modern appearance |
| Database | SQLite via rusqlite | Embedded, zero infrastructure |
| Testing | cargo test + insta | Native Rust testing with snapshot support |
| Dev tooling | cargo-watch | Auto-reload during development |

---

## AgentClinic Domain

Same whimsical domain as the original course. AI agents are "patients" at a clinic:

### Core Entities

- **Agents** - AI agents as patients (name, model, framework)
- **Ailments** - Degradation modes (Hallucination, Context Rot, Persona Collapse, etc.)
- **Treatments** - Remediation prescriptions (Context Infusion, Prompt Recalibration, etc.)
- **Visits** - Clinical workflow: triage -> diagnosis -> prescription -> follow-up

### Feature Build-Up (Roadmap Phases)

1. Hello Actix - Basic server, single route, cargo setup
2. Base Layout - Askama layout template, PicoCSS, responsive
3. Agent List + Detail - SQLite, migrations, seed data, CRUD
4. Ailments & Treatments catalog - Many-to-many relationships
5. Visit workflow - Booking, triage state machine
6. Dashboard - Summary stats, overview page

---

## Need Types

Defined in `ubproject.toml`:

| Directive | Title | Prefix | Purpose |
|-----------|-------|--------|---------|
| `feature` | Feature | `FEAT_` | High-level feature descriptions (roadmap items) |
| `req` | Requirement | `REQ_` | Functional/non-functional requirements |
| `spec` | Specification | `SPEC_` | Design/implementation specifications |
| `impl` | Implementation | `IMPL_` | Implementation records |
| `test` | Test Case | `TC_` | Validation criteria |
| `decision` | Decision | `DEC_` | Architectural decisions |
| `risk` | Risk | `RISK_` | Risks and mitigations |

### Traceability Chain

```
feature --requires--> req --specified_by--> spec --implemented_by--> impl --verified_by--> test
                       |
            decision --constrains--> req
                       |
                  risk --mitigates--> req
```

### Link Types

| Option | Outgoing | Incoming |
|--------|----------|----------|
| `requires` | requires | required by |
| `specified_by` | specified by | specifies |
| `implemented_by` | implemented by | implements |
| `verified_by` | verified by | verifies |
| `constrains` | constrains | constrained by |
| `mitigates` | mitigates | mitigated by |

### Introduction Progression

- L02: `feature`, `decision` (constitution)
- L03: `req`, `spec`, `test` (feature spec)
- L04: `impl` (implementation)
- L06: `risk` (replanning)

---

## Schema Validation

Uses sphinx-needs native schema validation via `schemas.json`.

### Local Validation Rules

| Rule ID | Type | Severity | What It Checks |
|---------|------|----------|----------------|
| `feature` | feature | violation | `FEAT_` ID pattern, status in [draft, planned, in_progress, done] |
| `req` | req | violation | `REQ_` ID pattern, `priority` required |
| `spec` | spec | violation | `SPEC_` ID pattern, status in [draft, review, approved] |
| `impl` | impl | violation | `IMPL_` ID pattern |
| `test` | test | violation | `TC_` ID pattern, `test_type` required |
| `decision` | decision | violation | `DEC_` ID pattern, status in [proposed, accepted, superseded] |
| `risk` | risk | violation | `RISK_` ID pattern, `severity` required |
| `id-uppercase` | all | warning | All IDs must be uppercase with numbers and underscores |

### Network Validation Rules

| Rule ID | Severity | What It Checks |
|---------|----------|----------------|
| `req-links-feature` | warning | Every `req` must link to at least one `feature` |
| `spec-links-req` | warning | Every `spec` must link to at least one `req` |
| `impl-links-spec` | violation | Every `impl` must link to at least one `spec` |
| `test-links-impl` | violation | Every `test` must link to at least one `impl` |

Design rationale: Early-chain links (req->feature, spec->req) are warnings because students are still learning. Late-chain links (impl->spec, test->impl) are violations because code without a spec is the anti-pattern the course teaches against.

### Schema Progression

- L00: Schema introduced, explained conceptually
- L02: Students hit their first local validation error (missing field)
- L03: First network validation (req must link to feature)
- L05: Full traceability chain enforced during validation lesson
- L10: `ubc check` runs the schema in CI

---

## Project Structure

Each lesson snapshot directory:

```
Lesson_NN/
├── docs/                          # Sphinx documentation (the specs)
│   ├── conf.py                    # Sphinx config (extensions, needs_from_toml)
│   ├── ubproject.toml             # sphinx-needs types, links, extra options
│   ├── schemas.json               # Need validation schema
│   ├── index.rst                  # Root toctree
│   ├── constitution/
│   │   ├── index.rst
│   │   ├── mission.rst            # Project mission (plain prose)
│   │   ├── decisions.rst          # .. decision:: directives
│   │   └── roadmap.rst            # .. feature:: directives
│   ├── features/
│   │   ├── index.rst
│   │   └── hello_actix/           # One dir per feature
│   │       ├── requirements.rst   # .. req:: directives
│   │       ├── plan.rst           # .. spec:: directives
│   │       └── validation.rst     # .. test:: directives
│   ├── implementation/
│   │   └── hello_actix.rst        # .. impl:: directives (added during L04)
│   └── reports/
│       ├── traceability.rst       # needtable: full matrix (introduced L05)
│       └── coverage.rst           # needflow + needpie (introduced L08)
├── src/                           # Rust source code
│   ├── main.rs
│   ├── routes/
│   ├── models/
│   ├── db/
│   └── templates/                 # Askama templates
├── migrations/                    # SQLite migrations
├── Cargo.toml
├── CHANGELOG.md
└── README.md
```

---

## Lesson Plan

### Lesson 00 - Sphinx & RST Foundation

**Original basis:** New (no equivalent in original course)

**Content:**
- Install Python, sphinx, sphinx-needs
- RST basics: headings, directives, roles, toctree
- First `.. req::` directive by hand - see it render
- ubproject.toml walkthrough: types, links, extra_options
- schemas.json introduction - "the rulebook"
- Install ubcode VS Code/IDE extension, run first `ubc check`

**Snapshot:** Empty Sphinx project with config, schema, one example need

### Lesson 01 - Environment Setup

**Original basis:** Environment Setup + Setup

**Content:**
- Install Rust, cargo, actix-web, rusqlite, askama
- Scaffold Cargo.toml, src/main.rs with hello world
- Wire up docs/ Sphinx project alongside src/
- Show the dual workflow: `cargo run` for app, `sphinx-build` for specs

**Snapshot:** Working Rust hello + working Sphinx build, both empty

### Lesson 02 - Creating the Constitution

**Original basis:** Creating the Constitution

**Key change:** Constitution as sphinx-needs directives with IDs, not plain markdown

**Content:**
- Write mission as prose RST (not a need - it's narrative)
- `.. decision::` directives for tech stack choices (DEC_001: "Use Rust", DEC_002: "Use Actix", etc.)
- `.. feature::` directives for roadmap phases (FEAT_001: "Hello Actix", FEAT_002: "Base Layout", etc.)
- First schema validation errors - learn to fix them
- `needtable` showing all decisions at a glance

**Snapshot:** Constitution with ~6 decisions, ~6 features on roadmap

### Lesson 03 - Feature Specification

**Original basis:** Feature Specification

**Key change:** Feature specs use `req`, `spec`, `test` directives with traceability links

**Content:**
- Branch for FEAT_001 Hello Actix
- Write `.. req::` directives linked to FEAT_001 (REQ_001: "Single route returns HTML", etc.)
- Write `.. spec::` directives linked to requirements (SPEC_001: "Actix HttpServer on port 8080", etc.)
- Write `.. test::` directives for validation criteria (TC_001: "curl returns 200", etc.)
- First network validation: schema checks that reqs link to features

**Snapshot:** Feature spec with ~4 reqs, ~4 specs, ~3 tests

### Lesson 04 - Feature Implementation

**Original basis:** Feature Implementation

**Key change:** Implement in Rust/Actix against traceable specs

**Content:**
- Implement Hello Actix in Rust against the specs
- Add `.. impl::` directives referencing the specs and actual source locations
- Schema enforces impl->spec links
- Run app, see pixels

**Snapshot:** Working Actix hello + impl directives

### Lesson 05 - Feature Validation

**Original basis:** Feature Validation

**Key change:** Validate using `needtable` traceability matrices + manual review

**Content:**
- Human-in-the-loop review of code vs. specs
- `needtable` traceability matrix: feature -> req -> spec -> impl -> test
- Update test directive statuses to pass/fail
- Fix spec drift (spec said one thing, code did another)
- Merge branch

**Snapshot:** All tests passing, traceability table complete

### Lesson 06 - Project Replanning

**Original basis:** Project Replanning

**Key change:** Replan with `needflow` diagrams, update need statuses, introduce risks

**Content:**
- Add testing framework (cargo test, insta)
- `.. risk::` directives introduced (RISK_001: "No test coverage", etc.)
- `needflow` diagram showing full traceability graph
- Responsive design requirement added - update existing needs, cascade changes
- Changelog skill (same concept as original)

**Snapshot:** Updated constitution, risk directives, needflow in reports/

### Lesson 07 - The Second Feature Phase

**Original basis:** The Second Feature Phase

**Key change:** Full cycle with more complex need graph

**Content:**
- Agents & Ailments feature - full cycle
- More complex need graph: multiple reqs, specs, impls, tests
- AI fatigue strategies carry over from original
- Sub-agent deep review
- `needpie` chart: req coverage by status

**Snapshot:** Two features complete, richer traceability

### Lesson 08 - The MVP

**Original basis:** The MVP

**Key change:** Generate traceability reports from needs.json, validate coverage

**Content:**
- Implement remaining roadmap features in one push
- `coverage.rst` report: needtable + needflow + needpie showing full project state
- Export needs.json - machine-readable traceability data
- Validate constitution held up under pressure

**Snapshot:** Full MVP app + comprehensive spec coverage reports

### Lesson 09 - Legacy Support

**Original basis:** Legacy Support

**Key change:** Reverse-engineer sphinx-needs specs from existing codebase

**Content:**
- Start from MVP code without docs/ - pretend it's legacy
- Reverse-engineer sphinx-needs specs from existing Rust code
- Generate constitution from code analysis
- Same workflow as original but output is traceable RST, not markdown

**Snapshot:** Legacy codebase with retrofitted sphinx-needs docs

### Lesson 10 - Build Your Own Workflow

**Original basis:** Build Your Own Workflow

**Key change:** Skills + ubcode CI integration + ubc validation in pre-commit

**Content:**
- Feature-spec skill (automates the three-file RST pattern)
- `ubc check` in pre-commit hooks - schema validation on every commit
- CI pipeline: sphinx-build + ubc check + needs.json export
- Skills, MCP, ubcode CLI - same ecosystem discussion as original

**Snapshot:** Skills directory, CI config, pre-commit hooks

### Lesson 11 - Pharaoh & Capstone

**Original basis:** Agent Replaceability (partially)

**Key change:** Pharaoh capstone replaces ACP/agent-switching content

**Content:**
- Install pharaoh skills
- AI-powered gap analysis: "which requirements have no implementation?"
- AI-powered impact analysis: "what breaks if I change REQ_003?"
- Traceability queries through natural language
- Redundancy checking across specs
- Course wrap-up: markdown specs -> sphinx-needs traceable specs -> pharaoh AI analysis

**Snapshot:** Pharaoh skills installed, example analysis reports

---

## Traceability Feature Progression

The traceability story builds gradually across lessons:

| Lesson | New Capability |
|--------|---------------|
| L00 | First need directive, basic schema |
| L02 | Need IDs, decision/feature types, local validation |
| L03 | Cross-type links, network validation |
| L05 | `needtable` traceability matrix |
| L06 | `needflow` diagrams, risk type |
| L07 | `needpie` charts |
| L08 | needs.json export, full coverage reports |
| L10 | `ubc check` in CI, automated enforcement |
| L11 | Pharaoh AI-powered analysis |
