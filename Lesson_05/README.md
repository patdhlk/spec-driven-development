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
