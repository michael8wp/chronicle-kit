# Occupation influence v1 — mild place-directed background mint prior

**Status:** Implemented (mild always-on prior + intensity curve). Leadership **amplifies**; it does not gate.  
**Rings:** affinities on Core content; weight computation in World-structure balance; optional map into Core mint.  
**Companion:** [economy-balance-v1.md](./economy-balance-v1.md), [module-boundaries.md](./module-boundaries.md).

## Intent

Abstract the messy real-world pattern that people **notice local resources and tend** toward related work — without simulating perfect attention or insight.

- Weighted **random** occupation pick for **background** NPCs (**BRZ+**)  
- **Slight** skew toward resource-relevant jobs (not a guarantee)  
- **NEO does not use place→occupation weighting** — Neolithic settlements have more people than differentiated occupations; mix stays uniform / heritage-only  
- From **BRZ** on, mild base intensity is always available; leadership **amplifies** by era  
- PC `mint_arrival` stays unweighted by default  

## Non-goals

- Labor markets, job boards, or runtime “what should this agent do now?”  
- Strong place typing that nearly eliminates off-biome jobs  
- Requiring elder / mayor / steward for the prior to exist  
- Welding seats / climate / mint into one required stack  
- Outward imports of governance types into Core  

## Content: `resource_affinity`

Optional map on each occupation record:

```json
"resource_affinity": {
  "res_copper_ore": 2.5,
  "res_tin_ore": 1.5
}
```

| Rule | Meaning |
|------|---------|
| Omit or `{}` | Neutral raw signal **1.0** |
| Keys | `res_*` ids; closed-world against the resource pack (CI) |
| Values | Finite ≥ 0 relative preferences |
| Authoring | Prefer 1–3 strong primaries; admin / pure security roles stay empty |

## Intensity curve (normative)

```text
final_weight = 1.0 + (raw_signal − 1.0) × intensity
```

| Situation | Intensity |
|-----------|-----------|
| **NEO** (any leadership state) | **0** — no occupational place-weighting |
| BRZ+ default (no leadership / unused) | **0.3** (`INFLUENCE_INTENSITY_BASE`) |
| Leadership occupied, **BRZ** | **0.5** |
| Leadership occupied, **IRN** | **0.7** |
| Leadership occupied, **CLA+** | **0.85** |

**CLA** = suggested next reference era after IRN (**Classical**). Any unknown post-IRN era id uses CLA+ intensity when leadership is occupied.

API: `influence_intensity_for_era(era_id, leadership_occupied)`.

Hosts pass `leadership_occupied` from their own seat/occupancy state. The weight function never imports Institutions types.

NEO occupation records may still carry `resource_affinity` for authoring continuity or host experiments, but the era intensity curve **forces neutral weights** unless a host bypasses `influence_intensity_for_era` and supplies a non-zero intensity by hand.

## Pure mechanism

```text
occupation_place_signal(occupation, resources, biomes, richness) → raw
occupation_place_weight(..., intensity) → final_weight
occupation_influence_weights(..., intensity) → map
```

### Raw signal

Uses the same place signal as economy balance:

```text
effective_abundance = baseline_abundance × biome_match × richness
```

```text
if resource_affinity empty:
    raw = 1.0
else:
    avg_eff = Σ (aff × effective_abundance(res)) / Σ aff   (aff > 0)
    emphasis = min(4.0, Σ aff)
    raw = max(FLOOR, (avg_eff / REF)² × (1 + emphasis))
```

| Constant | Value | Role |
|----------|-------|------|
| `OCCUPATION_INFLUENCE_FLOOR` | **0.05** | Floor on **raw** only |
| `REF` | **0.7** | Abundance reference |

At base intensity 0.3, a strong on-biome specialist typically lands near **~1.5–1.7** vs neutral **1.0** (slight). Off-biome specialists stay well above “vanished” (often ~0.7+ after blend).

## Core mint integration

| API | Behavior |
|-----|----------|
| `mint` / `mint_background` | Unchanged (uniform or heritage-only) |
| `mint_background_weighted(..., Some(map))` | Weighted pick; missing ids default to 1.0 |
| `mint_with_heritage_and_weights` | Heritage × place (multiply) |
| `mint_arrival` | Unweighted (PC path) |

Eligibility is unchanged: weights only bias among eligible occupations.

## Join helper

```text
mint_background_with_influence(..., richness, intensity)
```

Caller chooses intensity (`INFLUENCE_INTENSITY_BASE` or `influence_intensity_for_era`).

## Sandbox

| Command | Effect |
|---------|--------|
| `balance influence [r] [lead]` | Weight table (default base 0.3; `lead` = era leadership intensity) |
| `balance influence lead` | Leadership intensity preview |
| `balance influence sample N [era] [r] [lead]` | Histogram |
| `mint influence [N] [era] [r] [lead]` | Mint residents under prior |

## Ring placement

```text
Institutions     may report leadership_occupied → higher intensity (optional)
World structure  biomes + signal + intensity blend
Goods            stocks/craft unchanged
CORE             optional weight map on mint; affinities on occupation records
```

## Claims

Software claim **S40** (CLAIMS.md). Do not claim automatic seat detection until a host/Institutions helper wires `leadership_occupied` from live seats.
