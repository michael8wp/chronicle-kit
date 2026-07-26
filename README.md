# chronicle-kit

Historical **era → skills → occupations** identity mint + multi-channel **body vitals** runtime for games and simulations.

| | |
|--|--|
| **Status** | Scaffold (PR1) |
| **Language** | Rust workspace |
| **Design** | [`../designs/era-skills-vitals-design.md`](../designs/era-skills-vitals-design.md) |
| **Claims** | [`CLAIMS.md`](./CLAIMS.md) |

```text
mint(era, seed) → Profile
spawn(Profile)  → BodyState + ActionAllowList
apply actions   → pure numeric channel changes
tick(n)         → passive hunger/fatigue/… rates
```

## Crates

| Crate | Role |
|-------|------|
| `era_skills` | Content pack load/browse + deterministic `mint` |
| `vital_graph` | Health / stamina / hunger / thirst / fatigue (`apply` + `tick`) |
| `chronicle_join` | Food resolve, body templates, `spawn` + allow-list |

## v0 definition of done (not yet implemented)

```text
mint(NEO, 42) → spawn(humanoid_default) → resolve food_grain → apply Eat
→ apply TakeDamage(10) → tick(10) → match golden fixture
```

## Build

```bash
cd C:\Projects\chronicle-kit
cargo test --locked
cargo clippy --workspace -- -D warnings
cargo fmt --check
cargo run -p validate_content -- data
```

### Vertical slice (definition of done)

```bash
cargo run -p mint_and_tick              # compare to golden
cargo run -p mint_and_tick -- --write-golden   # regenerate fixture after intentional changes
```

```text
mint(NEO, 42) → spawn(humanoid_default) → food_grain → TakeDamage(10) → tick(10)
```

## Content (`data/`)

| Path | Role |
|------|------|
| `pack.json` | Pack-level `content_version` |
| `schema/` | JSON Schema for all content types |
| `eras/` | Era records (NEO shell) |
| `skills/` | Skill arrays (empty until PR3) |
| `occupations/` | Occupation arrays (empty until PR3) |
| `body_templates/` | e.g. `humanoid_default.json` |
| `foods/` | e.g. `food_grain.json` |

## Non-goals (v0)

- No Godot/Bevy bindings in core  
- No mana / magic (later feature pack)  
- No MMO hosting / accounts  
- No physics cosplay (see CLAIMS)

## License

UNLICENSED / TBD (product choice open).

## Content tone

Hard-historical education for v0 (Neolithic seed). Later expansions through modern tech, skills, and occupations. Magic systems fold into vitals later, not in the default channel set.
