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
cd docs && uv run --with sphinx --with "sphinx-needs[plotting]" sphinx-build -b html . _build/html  # Docs build but are empty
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
