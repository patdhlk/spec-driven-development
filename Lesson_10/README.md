# Lesson 10: Build Your Own Workflow

## What You'll Learn

- Create an agent skill that automates the feature-spec workflow
- Set up `ubc check` and `sphinx-build` in pre-commit hooks
- Configure a CI pipeline for automated spec validation
- Export and use needs.json for external tooling

## What Changed from Lesson 08

- Added `skills/feature-spec/skill.md` — automated spec creation
- Added `.github/workflows/specs.yml` — CI spec validation
- Added `.pre-commit-config.yaml` — pre-commit hooks

## Try It

1. Install pre-commit: `uv tool install pre-commit && pre-commit install`
2. Make a change to an RST file and commit — watch the hook validate
3. Use the feature-spec skill: tell your agent to use the `feature-spec` skill
4. Push to GitHub and watch the CI pipeline run
5. Download the needs.json artifact — explore the machine-readable data

## Key Concept

Skills automate your SDD workflow. The feature-spec skill encodes the same
three-file pattern you've been following manually. Pre-commit hooks and CI
ensure specs stay valid even when multiple people contribute. This is where
spec-driven development scales from solo work to team collaboration.
