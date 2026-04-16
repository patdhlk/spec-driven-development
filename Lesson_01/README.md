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
