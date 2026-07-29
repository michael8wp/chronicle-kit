# People-conflict v1 — incidents, fallout, feuds

**Not** multipass PvP. **Not** a crime/justice sim. Host combat (XR/desktop) still owns body damage; the kit records **social consequences**.

## Normative decisions

| Topic | Decision |
|-------|----------|
| Role | **Incident hooks + social fallout** |
| Combat | **Host-reported after strike** — kit does not roll people-PvP damage |
| Kinds | **harm**, **theft**, **breach**, **insult** |
| Fallout | **Standing + cohesion + feud record** (no auto-arrest) |
| Scope | **Authority-local** `ConflictBook`; parties = actor or community |
| Arrest / exile / bounty | Host on top of feuds |

## Distinct from

| Surface | Role |
|---------|------|
| `vital_graph` / combat hosts | Body channels, strike resolve |
| `defense` | Community vs **animals** / raids |
| `contracts` | Obligation state; breach can **feed** an incident |
| `social` `penalize_harm` | Lower-level standing adjust (still used) |

## Shapes

```text
ConflictParty { kind: actor|community, id }
ConflictKind = harm | theft | breach | insult

ConflictIncident {
  id, kind, actor, target, place_id?, tick, severity,
  contract_id?, feud_id?
}

Feud { id, a, b, heat, open, opened_tick, last_tick, last_incident_id? }

ConflictBook { incidents, feuds, feud_by_pair }
ConflictFallout { incident_id, feud_id?, community_standing?, dyadic_standing?, cohesion?, social_applied }
```

Default severity: insult 0.25 · breach 0.40 · theft 0.55 · harm 0.70  
Feud opens/heats when severity ≥ ~0.35 (insult alone records without new feud).

## API

```text
report_incident(book, social, standings, cohesion?, kind, actor, target, place, tick, severity?, contract_id?)
report_contract_breach(...)
severity_from_damage(damage)   // host combat → severity
book.has_open_feud / feuds_involving / cool_feud
```

When `SocialMode::Off`: incident + feud still recorded; standing/cohesion unchanged.

## Host loop (recommended)

```text
1. resolve_strike / apply body damage (combat host)
2. if person target harmed: report_incident(Harm, severity_from_damage(...))
3. if theft of bag/stocks: report_incident(Theft, …) after inventory move
4. contract breach → report_contract_breach (or sandbox contract breach)
5. gates (mentor/craft/defense) already read standing; feuds are host AI hints
```

## Sandbox

```text
conflict list
conflict harm|theft|insult <actor_idx|town>
conflict breach <contract_id>
conflict cool <feud_id> [close]
contract breach <id>          # also opens conflict incident (use breach … quiet to skip)
```

## Out of scope (v1)

- Multipass people combat tables  
- Courts, warrants, jails  
- Auto-breach/auto-arrest on tick  
- Cross-server feuds on passport  
- Weapon-feel in this module  
