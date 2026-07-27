# Social access v1 (optional) — standing, cohesion, multi-community empire

**Not** moral alignment. **Not** required for Core kit compliance.

## Intent

**PCs and NPCs** share one path:

```text
help / defend / host events
  → standing in community A, B, C…
  → accepted as resident (per place)
  → multiple residencies = multi-settlement influence (“empire” seed)
```

Empire here means **soft multi-holding power** (influence score, resident seats), not a victory condition or global karma.

## When the host declines this module

| Behavior | Rule |
|----------|------|
| Standing / cohesion | Ignored (`SocialMode::Off`) |
| Mentor / craft / defense | Competence-only (legacy) |
| Residency | Host calls `become_resident` freely |
| Multi-community | Still allowed on `Profile.community_memberships` |
| Density sample default | Prefer **primary community of residence** via `primary_community_id` |

## When enabled (`SocialMode::On`)

### Standing (same for PC and NPC)

Local **access** (0..1) of a subject toward a scope:

- `StandingScope::Community(id)` — town acceptance  
- `StandingScope::Actor(id)` — dyadic willingness  

Gain standing (joint defense, help, host events) → pass `resident_standing_threshold` → `try_accept_as_resident`.  
Repeat in other communities → **multi-seat holdings**.

### Holdings & influence

| API | Role |
|-----|------|
| `list_community_holdings` | Standing + residency + tier per community |
| `HoldingTier` | Stranger → Known → Accepted → Resident |
| `empire_influence` | Soft multi-settlement weight (host HUD / AI) |
| `holdings_at_least(..., Resident)` | Count of “empire seats” |

### Cohesion (place-level)

Low cohesion: travelers need higher standing; defense desertion; fear/free-rider strain.

### Gates

```text
will_mentor / will_craft_for / will_deploy_defense
can_accept_as_resident / try_accept_as_resident
defense_cohesion_multiplier
```

## Multi-community climate & treasury

See `chronicle_join::governance`:

- `MultiClimate` — tech floor **per community** (dual residents do not merge climates)  
- `CommunityTreasury` / `levy_resources` / `transfer_tribute` — pure stock moves; host fiction for tax/empire  
- `ExecutiveSeat` — informal NEO (elder/council/watch) → concrete BRZ (archive/treasury/levy/steward)  
- `rank_seat_candidates` / `rank_seat_seek_targets` — same for PC and NPC ambition  

## Non-goals

- Good/Evil alignment meters  
- Global karma on Passport v1  
- Automatic conquest AI (host uses seatseek scores)  
- Dialogue / full crime courts (host) — light people-conflict incidents: [people-conflict-v1](./people-conflict-v1.md)  

