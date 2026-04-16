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
