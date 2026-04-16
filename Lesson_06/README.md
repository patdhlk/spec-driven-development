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
