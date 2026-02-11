# PURE NONSENSE ENGINEERING — ARCHITECTURE

## Core Philosophy
We build systems **knowing they will fail** — then fail them *on purpose* to learn.

## Intentional Nonsense Patterns (Week 1)
| Nonsense Pattern          | Why It's Bad               | What We'll Learn               |
|---------------------------|----------------------------|--------------------------------|
| Hardcoded IPs             | Breaks on network change   | Service discovery              |
| No timeouts               | Infinite hangs             | Circuit breakers               |
| Global mutable state      | Race conditions            | Concurrency primitives         |
| No healthchecks           | Silent failures            | Liveness/readiness probes      |
| Shared DB without pooling | Connection exhaustion      | Connection management          |

## Chaos Injection Plan
1. Day 1: Kill `rust-service` container → watch `python-service` hang
2. Day 2: Fill PostgreSQL with nonsense → observe connection pool exhaustion
3. Day 3: Inject 5s latency between containers → watch timeouts cascade

## Success Metric
System must **fail predictably** — we document every collapse in `CRASH_JOURNAL.md`