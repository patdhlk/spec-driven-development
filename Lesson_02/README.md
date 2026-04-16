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
