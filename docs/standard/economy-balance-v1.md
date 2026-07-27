# Economy balance v1 — biomes, abundance, scalable floors

## Formula

```text
effective_abundance = baseline_abundance × biome_match × richness
```

| Term | Meaning |
|------|---------|
| `baseline_abundance` | Resource catalog weight |
| `biome_tags` | Natural biomes (`general` = widespread) |
| `biome_match` | 1.0 if match / general; **0.15** off-biome (trade trickle) |
| `richness` | Host scalar (area, surplus, events); default 1.0 |

## What scales

| Surface | Behavior |
|---------|----------|
| Worldgen seed stocks | `seed_stocks_for_biomes` ≈ abundance × pop × 4 |
| Era transition floors | `scale_transition_resource_floors` (clamp 0.35–2.5×) |
| Suggested levy / tribute | Fraction of stocks × abundance factor (never over-drain) |
| Sandbox | `balance audit` / `seed` / `tax` |

Occupation **counts** stay era-authored (labor mix). Resource **floors and levies** track place wealth so mountain camps are not held to river-plain grain quotas at full weight.

## Comb notes (reference pack)

- Tin is mountain-primary; grassy plain sees ~0.15× trickle.  
- Fish/reeds need `river_valley`.  
- Meat-chain abundance vs animal dens ratio ~0.35–4 is healthy.  
- Raising `richness` scales seed + levy room without editing content.
