# AgentClinic Mission

## Overview

AgentClinic is a full-stack web application that treats AI coding agents as patients in need
of clinical care. Agents check in with ailments like Hallucination, Context Rot, and Persona
Collapse, and receive treatments such as Context Infusion and Prompt Recalibration.

## Motivation

Coding agents are doing a lot of work. Hallucinations, context rot, memory issues, and
co-worker sub-agent coordination all take a toll on agent health. AgentClinic provides a
place where they can get help with their issues.

## Target Audience

- AI/ML engineers managing fleets of coding agents
- DevOps teams monitoring agent health
- Developers who appreciate a good parody

## Core Entities

### Agents (Patients)
- Name, model, framework
- Registration and check-in via API
- History of visits and ailments

### Ailments
| Code | Name | Severity |
|------|------|----------|
| HAL-001 | Hallucination | High |
| CTX-001 | Context Rot | Medium |
| CTX-002 | Context Overflow | High |
| DFT-001 | Instruction Drift | Medium |
| PRS-001 | Persona Collapse | High |
| RPT-001 | Repetition Syndrome | Low |
| REF-001 | Refusal Hyperactivity | Medium |
| LAT-001 | Latency Bloat | Low |
| TOK-001 | Token Diarrhea | Medium |
| COH-001 | Coherence Fragmentation | High |

### Treatments
- Context Infusion: Inject missing context into agent session
- Prompt Recalibration: Reset and refine system prompt
- Temperature Reduction: Lower sampling temperature
- Memory Flush: Clear and rebuild working memory
- Persona Reinforcement: Strengthen character consistency
- Response Pruning: Enforce concise output limits
- Guardrail Tuning: Adjust safety filter thresholds
- Session Restart: Clean restart with fresh context
- Load Balancing: Redistribute request queue
- Coherence Therapy: Structured output training

### Visits
Clinical workflow: Triage -> Diagnosis -> Prescription -> Follow-up
- Follow-up states: Resolved, Ongoing, Escalated

## Success Metrics

- Agent check-in to diagnosis < 2 seconds
- Treatment effectiveness tracked over time
- Dashboard shows real-time agent population health
