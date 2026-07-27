# Community Climate v1 (normative)

## Principle

**Context is local.** There is no required global tech tree. Each community (village, ward, caravan, shard cell) has its own majority floor derived from a **sample of people present**.

## Density config

Rust: `CommunityDensityConfig`

| Field | Default | Normative meaning |
|-------|---------|-------------------|
| `min_fraction` | `0.80` | Majority among **counted** sample |
| `min_sample_size` | `5` | Below this → **empty** tech floor |
| `min_holders` | `1` | Absolute minimum holders per tech |
| `residents_only` | `true` | Travelers do not count |

### Named presets (standard profiles)

| Name | min_sample_size | min_holders | Intent |
|------|-----------------|-------------|--------|
| `camp()` | 3 | 2 | Temporary sites; still resists 1–2 person exploits |
| `town()` | 8 | 2 | Settled places |
| `city()` | 20 | 3 | Dense urban majority |
| `default()` | 5 | 1 | General-purpose |

## Derive algorithm (normative)

```text
sample = residents of community_id among present   // if residents_only
       OR all members of community_id
N = |sample|
if N < min_sample_size:
  tech_flags = {}
else:
  for each tech T in content:
    holders = count in sample unlocking T
    need = max(ceil(N * min_fraction), min_holders)
    if holders >= need: include T
```

Optional: fill `item_classes` from item catalog `common_via_tech` given resulting flags.

## API

```text
derive_community_context(pack, community_id, present, density, era_id?, items?)
derive_community_tech_flags(...)
community_presence_summary(...)
```

## Conformance expectations

1. Two bronze specialists as only residents of a **camp** with `town()` density → no full town floor.  
2. Enough residents meeting density → tech flags appear.  
3. Travelers with elite skills do not set floor when `residents_only`.  
4. Two communities with different samples → independent flags.

## Hand-authored contexts

`data/contexts/*.json` are **offline author samples**, not live global truth. Live hosts re-derive from membership.
