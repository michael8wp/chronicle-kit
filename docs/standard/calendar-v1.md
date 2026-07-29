# Calendar v1 — civil time + seasonal sim

## Normative decisions

| Topic | Decision |
|-------|----------|
| Role | **Full seasonal sim** — crop / hunt / campaign factors, lean seasons, festival windows |
| Authority | **`world_tick` only** — calendar is a pure projection (`civil_date` / `season_factors_at`) |
| Granularity | **Year + season + day_of_season** (no required months/hours) |
| Config | **Code defaults + host override** (`CalendarConfig`) |
| Era calendars | **No** — mixed-era multi-community worlds share one civil clock; hosts skin labels |
| Snapshot | Store **`world_tick`**; re-derive season (no mandatory calendar blob) |

## Why not era-specific calendars

Communities in one authority dump need not share an era. A single civil projection keeps multiplayer clocks coherent. Display names (planting feast, regnal year) stay host presentation.

## Document shape

```text
CalendarConfig {
  ticks_per_day,          // default 10
  days_per_season,        // default 30
  seasons: [SeasonDef…],  // default spring→summer→autumn→winter
  epoch_label?
}

SeasonDef {
  id, crop, hunt, campaign, forage, lean,
  festivals: [{ id, start_day, end_day }]  // 0-based days in season
}

CivilDate { tick, year, season_index, season_id, day_of_season, day_of_year, absolute_day }
SeasonFactors { season_id, crop, hunt, campaign, forage, lean, festivals[] }
```

Year length = `days_per_season × seasons.len()` days.

## Default season table (abstract)

| Season | crop | hunt | campaign | lean | Festival |
|--------|------|------|----------|------|----------|
| spring | 1.15 | 1.05 | 0.75 | no | planting d0–2 |
| summer | 1.20 | 0.95 | 1.35 | no | midsummer d14–16 |
| autumn | 1.40 | 1.25 | 0.90 | no | harvest_feast d20–24 |
| winter | 0.40 | 0.70 | 0.35 | **yes** | midwinter d14–16 |

Hosts may replace the whole table; factors clamp to finite ≥ 0.

## Sim hooks

| API | Use |
|-----|-----|
| `seasonal_richness(r, factors)` | Seed stocks / abundance × crop |
| `scale_yields_for_hunt(map, factors)` | Harvest yields × hunt |
| `levy_season_scale(factors)` | **0.55** when lean, else **1.0** (softer winter levy) |
| `campaign_open()` | `campaign ≥ 1.0` (summer by default) |
| `active_festivals` / festival ids on factors | Host rituals / markets |

Biome formula unchanged: `effective_abundance = baseline × biome_match × richness`.  
Season multiplies **richness** (or yields) at the host edge — not a second biome system.

## Sandbox

```text
date | calendar
date day <absolute_day>
date advance [n_seasons]
date spring|summer|autumn|winter
```

`balance seed` / `balance tax` / hunt harvest use current season factors.

## API

```text
civil_date(tick, cfg)
season_factors_at(tick, cfg)
active_festivals / ticks_to_next_season / tick_at_absolute_day
format_civil_date
CalendarConfig::standard()
```

## Out of scope (v1)

- Months, weekdays, hours as required fields  
- Lunar phases / true astronomy  
- Per-community or per-era civil systems  
- Auto-applying festival economy events (host decides markets)  
- Replacing body tick with “days only”  
