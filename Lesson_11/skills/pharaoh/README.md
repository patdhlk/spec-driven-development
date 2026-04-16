# Pharaoh Skills for AgentClinic

[Pharaoh](https://github.com/useblocks/pharaoh) is an agentic skillset for
AI-powered requirements engineering on sphinx-needs projects.

## Available Skills

Pharaoh provides 10 specialized skills organized around the requirements
lifecycle:

### Authoring & Analysis
- **Requirement Authoring** — AI-assisted creation of well-formed needs
- **Impact Assessment** — Analyze what changes when a need is modified
- **Gap Detection** — Find requirements without implementations or tests

### Traceability
- **Link Navigation** — Query relationships across need types
- **Code Reference Tracking** — Connect needs to source locations
- **Redundancy Checking** — Find duplicate or overlapping needs

### Change Management
- **Change Impact** — "What breaks if I change REQ_003?"
- **Implementation Planning** — Generate impl tasks from specs

### Verification & Release
- **Coverage Validation** — Verify all reqs have tests
- **Release Readiness** — Check completeness metrics

## Setup

Install pharaoh skills from the useblocks repository:

```bash
# Follow the installation instructions at:
# https://github.com/useblocks/pharaoh
```

## Example Queries

Once installed, you can ask your coding agent:

- "Use pharaoh to find all requirements without implementations"
- "Use pharaoh to assess the impact of changing REQ_007"
- "Use pharaoh to check if we're ready for release"
- "Use pharaoh to find redundant specifications"
