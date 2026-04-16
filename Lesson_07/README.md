# Lesson 07: The Second Feature Phase

## What You'll Learn

- Implement a complex multi-entity feature (Agents + Ailments)
- Write a larger need graph with many interconnected requirements
- Use `needpie` charts to visualize requirement coverage
- Split Rust code into modules (routes, models, db)
- Work with SQLite migrations and seed data

## What Changed from Lesson 06

- Added `docs/features/agents_ailments/` with full spec triad
- Added `docs/implementation/agents_ailments.rst` with impl records
- Created modular Rust code: db.rs, models.rs, routes/
- Added SQL migrations with seed data (5 agents, 10 ailments)
- Added Askama templates with shared layout
- Added `needpie` coverage chart to reports

## Try It

1. Run `cargo run` and browse agents at http://127.0.0.1:8080/agents
2. Click an agent to see their diagnosed ailments
3. Browse the ailment catalog at /ailments
4. Build docs and view the needpie coverage chart
5. Check the traceability matrix — can you find every req -> spec -> impl chain?
