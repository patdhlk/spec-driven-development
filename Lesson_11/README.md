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
