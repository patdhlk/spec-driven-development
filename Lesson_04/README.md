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
