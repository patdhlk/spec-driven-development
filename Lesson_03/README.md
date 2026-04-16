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
