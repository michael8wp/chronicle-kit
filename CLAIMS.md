# Claims registry — chronicle-kit

**Status:** Active software project (v0). Software claims only.

| Tier | Meaning |
|------|---------|
| **S — Software** | Code does this on a machine |
| **N — Numerical** | Deterministic sim outputs under fixed seed + content (in-simulator) |
| **H — Hypothesis** | Game design / historical framing ideas |
| **X — Forbidden** | Must not appear as product claims |

## S — Supported (target v0)

| ID | Claim |
|----|--------|
| S1 | `era_skills::mint` produces a `Profile` from era + seed + constraints |
| S2 | Content pack loads from strict JSON; CI rejects `//` comments and dangling skill refs |
| S3 | `vital_graph` applies pure-numeric actions and passive ticks to channel balances |
| S4 | `chronicle_join::spawn` maps Profile → BodyState; host resolves foods to actions |
| S5 | Golden fixture for seed 42 mint→spawn→eat→damage→tick is deterministic within f64 abs eps 1e-9 |

## X — Forbidden product claims

Do **not** claim in README or crate rustdoc:

- LIGO / Virgo / GW170817 “reproduction” or multimessenger physics validation  
- Wheeler–Feynman / first-principles spacetime physics as this product’s purpose  
- EM / strong / weak / Higgs / gravitational field simulation as game vitals  
- That this is a peer-reviewed historical encyclopedia of all human occupations  

Honest discussion of renounced prior art may live in **this file** and `docs/**` only.

## Prior art (read-only)

| Archive | Role |
|---------|------|
| `C:\Projects\World-Building\era-skills-engine` | Content inspiration (occupations/skills); was entangled with bevy_godot4 |
| `C:\tstn_engine` | Graph/step salvage patterns only; physics packaging discarded |

## Preferred one-liner

> **chronicle-kit** — historical skill/occupation identity mint + multi-channel body runtime for games and sims. Local library first; not an MMO host.
