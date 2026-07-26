# Design Document: Era Skills + Vitals Graph (Modular Identity & Runtime Substrate)

| Field | Value |
|-------|--------|
| **Title** | Era Skills + Vitals Graph — Modular Character Identity & Runtime Body Sim |
| **Working name / repo** | **chronicle-kit** |
| **Repo path** | `C:\Projects\chronicle-kit` |
| **Author** | design-doc-writer / architecture session |
| **Date** | 2026-07-25 |
| **Status** | Approved for implementation · rev 5 — Appendix A combat (post-v0) |
| **Version** | 0.0.1 design · rev 5 |
| **Audience** | Engineers scaffolding a fresh repo from this document |
| **Branding note** | **Not** `tstn_engine`, **not** `bevy_godot4`, **not** physics packaging. Product name: **chronicle-kit**. Archives stay clean. |

---

## Overview

This project is a **fresh repository** that provides two cooperating libraries and a thin join:

1. **`era_skills`** — Historical capability graph and character-identity **mint**. Eras (Paleolithic, Neolithic, …) contain versioned skill trees and occupations. `mint(era, seed, constraints) → Profile` produces hard-coded NPCs, AI NPC seeds, or random player characters with historically framed loadouts.

2. **`vital_graph`** — Runtime multi-channel body balances (software shape salvaged from TSTN, domain fully renounced). Channels: health, stamina, hunger, thirst, fatigue. Discrete `tick`/`step` with transfer, decay, burn. **No physics cosplay** (no EM/grav fields, no GW170817, no Wheeler–Feynman marketing). **No mana/magic in v0** (later pack / feature flag only).

3. **`chronicle_join`** — Thin join: `mint → spawn → tick`. Profile (identity) maps once to initial `BodyState` + `ActionAllowList`. Tick mutates only runtime; retrain/respawn may re-mint.

**Repository:** `C:\Projects\chronicle-kit` (Rust Cargo workspace).

**Tone (locked):** hard-historical education. Content will grow over time through successive historical eras into modern tech, skills, and occupations. Magic systems may enter `vital_graph` later as a separate pack/feature — **not v0**.

**v0 is a local vertical slice**, not an MMO or public hosting platform. Definition of done (from TSTN `SALVAGE.md`, with normative action ordering):

```text
1. era_skills.mint(era="NEO", seed=42, default constraints) -> Profile
2. chronicle_join.spawn(Profile, humanoid_default) -> BodyState + ActionAllowList
3. Host resolves food_grain -> Action::Eat { numerics }; body.apply(Eat); body.apply(TakeDamage { amount: 10.0 })
4. body.tick(10)  // passive + cross-channel only; actions are OUTSIDE the tick loop
5. assert Profile + final BodyState match data/fixtures/mint_tick_golden.json (f64 epsilon policy below)
6. no mention of LIGO / GW170817 / Wheeler–Feynman in the README
```

---

## Background & Motivation

### Two prior engines, one mental model

| Thread | Path | Role | Status |
|--------|------|------|--------|
| **Character / civilization** | `C:\Projects\World-Building\era-skills-engine` | Occupations + skill-tree JSON, historical framing | Content-rich but **entangled with upstream `bevy_godot4` crate/README**; skill trees use nonstandard `//` comments |
| **Runtime graph** | `C:\tstn_engine` | Multi-channel balances, rate transfer, damping, JSON scenarios, seed culture | **Archived** with honesty pass (`CLAIMS.md`, `SALVAGE.md`, `POSTMORTEM.md`); physics packaging must **not** ship |

The postmortem insight worth keeping: *transactional graphs that mint consistent states* are a general pattern. Physics was one domain; **NPC/PC identity generation + body runtime** is the shippable product pivot.

### Pain points of the current state

1. **era-skills-engine is not a SoR for identity** — crate name/packaging is Bevy–Godot bridge (`Cargo.toml` `name = "bevy_godot4"`); skill/occupation data rides along an engine glue tree.
2. **Content is not CI-gated** — `data/skills/skill-tree.json` and root `skills-tree.json` contain `//` comments (strict parsers fail). Note: `data/occupations/occupations.json` is already **comment-free** valid JSON; port risk is mainly skills stubs + name→id integrity, not occupation comment stripping.
3. **Skill stubs vs occupations** — Only ~9 skills are fully authored in the skill-tree; occupations (~90) often reference skills that exist only as `//` comment names. Shipping without a **closed-world** seed set would produce dangling refs.
4. **TSTN software shape is valuable; claims are not** — multi-channel tokens, discrete step, scenario JSON, monitors, init/step/models split are salvageable (`SALVAGE.md`). EM/strong/Higgs/grav names, phase rotation, advanced-wave reverse pass, and GW170817 product myth are **leave-behind**.
5. **No thin join exists** — identity mint and body tick never met at a typed `spawn` boundary.

### Why greenline-plants discipline

`C:\Users\micha\greenline-plants\docs\design.md` demonstrates:

- Content-as-code (versioned JSON, schema, CI fail on invalid content)
- Explicit dual-surface product thinking (free catalog vs generate/score path)
- Ordered PR plan with independent mergeability
- Key Decisions table + open questions
- Golden fixtures + regenerate tooling

This design adopts that **process discipline** for a library monorepo (not a web product).

### Dual-funnel analogy (product shape, v0 honesty)

| Greenline | This project (v0) |
|-----------|-------------------|
| Free encyclopedia browse | **Content JSON on disk + `ContentPack` read APIs** (`list`/`get` by id). No dedicated browse CLI in v0 DoD; optional `examples/browse_neo` is nice-to-have after load works |
| Paid quiz → scored plan | **`mint`** → constrained random (or fixed) **Profile** from seed + constraints |
| Same plant SoR powers both | Same era/skill/occupation SoR powers catalog reads + mint |

v0 does **not** ship a full free “encyclopedia UI”; browse = loadable catalog with typed accessors.

---

## Goals & Non-Goals

### Goals (v0)

| # | Goal | Success signal |
|---|------|----------------|
| G1 | Modular crates with clear public APIs | Crates `era_skills`, `vital_graph`, `chronicle_join`; docs + unit tests |
| G2 | Content schema + CI validation | Strict JSON (no `//`); JSON Schema; closed-world skill refs; cycles error |
| G3 | Deterministic mint | Same `(era, seed, constraints)` + pinned content → same `Profile` (seed-only RNG; see Key Decisions) |
| G4 | Deterministic tick | Same starting `BodyState` + action sequence → same channels within epsilon policy |
| G5 | Vertical slice example | `examples/mint_and_tick`: mint NEO → spawn → Eat → TakeDamage → tick(10) → golden |
| G6 | Salvage software patterns only | Multi-channel balances, rate transfer, damping, scenario JSON, init/step split — **no physics branding** |
| G7 | Closed-world NEO seed content | Explicit inventory of skill + occupation ids; every occupation skill resolves |
| G8 | Fresh branding | Repo **chronicle-kit** at `C:\Projects\chronicle-kit`; README does not claim LIGO, EM fields, or Bevy/Godot as core deps |
| G9 | Hard-historical content tone | Skill/occupation prose is educational / historically framed; no fantasy magic in v0 content |

### Content roadmap note (goals vs v0 scope)

| Horizon | Content scope |
|---------|----------------|
| **v0 (this design)** | **NEO closed-world seed only** — small complete skill/occupation set; vertical slice mint→spawn→tick |
| **Post-v0 (planned)** | Expand era packs in hard-historical educational order toward **all modern tech, skills, and occupations** (Paleolithic → … → industrial → contemporary). Still content-as-code + closed-world validation per pack. |
| **Later (not scheduled in v0)** | Magic systems as optional **`vital_graph` feature / content pack** (e.g. `mana` channel) — **feature-gated off until then**; not mixed into default v0 channels |

### Non-Goals (v0)

- **No Godot, Bevy, or game-engine requirement** for core libraries (engines are optional future consumers)
- **No LIGO / GW170817 / Wheeler–Feynman / EM-grav field physics** packaging or marketing
- **No accounts, multiplayer, MMO hosting, or global public substrate** in v0
- **No full historical encyclopedia** of all eras — v0 ships **one era (NEO)** with a small closed skill/occupation set (modern eras are long-term content work, not v0)
- **No mana / magic systems** in v0 — later pack / feature flag only; default channel set excludes mana
- **No spatial AoE / world graph** required for v0
- **No AI LLM integration** for mint (seeded combinatorial mint only)
- **No multipass combat** (offer / counter / resolve) — pure-numeric Eat / TakeDamage / Rest + passive decay only; combat is post-v0 ([Appendix A](#appendix-a--combat-resolve-post-v0))
- **No resurrection of `tstn_engine` or `era-skills-engine` packaging** — copy content/patterns, not product identity
- **No dedicated browse CLI or web UI** in v0 DoD (read APIs on `ContentPack` only)

### Long-term north star (out of v0 scope)

Public global games-space substrate for NPC/PC generation, powered by expanding hard-historical era content through modernity. v0 must prove the local vertical slice first. README/CLAIMS must not market v0 as that substrate.

---

## Key Decisions

| Decision | Choice | Rationale |
|----------|--------|-----------|
| **Product / repo name** | **chronicle-kit** | User decision (final). Path: `C:\Projects\chronicle-kit`. |
| **Primary language (v0)** | **Rust** workspace | User decision (final). Prior engines Rust; deterministic sim + strong typing; WASM later. |
| **Content tone** | **Hard-historical education** | User decision (final). Expand over time through modern tech/skills/occupations; no fantasy framing in v0. |
| **Mana / magic** | **No in v0** — feature flag `mana` remains **off**; magic later into vitals as optional pack | User decision (final). Not mixed into default channels. |
| **Repo layout** | Cargo workspace: `era_skills` + `vital_graph` + **`chronicle_join`** | Clear SoR boundaries; join crate name is fixed (not “spawn” as crate name). |
| **Identity vs runtime** | Separate crates | Creation is catalog sample; runtime is dynamical system. |
| **Join surface** | Crate **`chronicle_join`** only | Hosts depend on join; pure crates stay decoupled. |
| **Content SoR** | Strict JSON under `data/` + JSON Schema + CI | Greenline pattern; forbids `//`. |
| **Content format** | **JSON only** (not RON/TOML) for v0 data | Matches greenline/CI; RON deferred (see Alternatives). |
| **Skill/occupation IDs** | `^skill_[a-z0-9_]+$`, `^job_[a-z0-9_]+$` | Stable graph edges; display names separate. |
| **Pack version** | Single **pack-level** `content_version` in `data/pack.json` (v0 one era) | Avoid dual version sources; eras omit independent version. |
| **Vitals channels (v0)** | `health`, `stamina`, `hunger`, `thirst`, `fatigue` | Mana **not shipped in v0** (feature-gated off; later pack only). SALVAGE listed mana as illustrative only. |
| **Numeric type** | `f64` + **epsilon compare** on goldens | `abs_eps = 1e-9` for channel floats; exact for ints/strings/bools. Not bit-identical multi-OS claim. |
| **RNG** | **`rand_chacha::ChaCha8Rng`** seeded from `u64` via `SeedableRng::seed_from_u64` | Stable algorithm; pin `rand` + `rand_chacha` in workspace `Cargo.lock`. **Not** `StdRng`. |
| **Seed mixing** | **Seed-only** for mint/spawn RNG (do **not** hash `content_version` into RNG) | Content edits that change eligible sets still change outputs; seed+same content = stable goldens. Profile still *records* `content_version` for audit. |
| **Tick model** | **Actions outside tick:** `apply` then `tick(n)` passive only | Clear scheduling; matches pure vitals crate. |
| **Action model (v0)** | **Model A:** `vital_graph::Action` is **pure numerics** only. Host/`chronicle_join`/example resolves `food_id` → Eat fields via `data/foods/*.json` lookup. | Keeps vitals pure; no food catalog inside `vital_graph`. |
| **Action enum variants** | `Eat { hunger_relief, thirst_relief, stamina_gain }`, `TakeDamage { amount }`, `Rest { fatigue_relief, stamina_gain }` | No `food_id` or `source` on the enum in v0. |
| **Allow-list enforcement** | **Host-only advisory** in v0: `ActionAllowList` returned by spawn; `BodyState::apply` does **not** check it. Example may assert allow-list contains `eat` before applying. | Avoids vital_graph depending on identity; join does not wrap apply. |
| **Graph library** | **No petgraph in v0** | Single-body multi-channel state. |
| **Skill tree structure** | Flattened records + ID refs | Schema-validatable. |
| **Engine bindings** | None in core | Pure lib + CLI example. |
| **Honesty / claims** | S-tier software only; **CI banned-term grep on README + crate rustdoc** (not `CLAIMS.md` / `docs/**`) | Honest CLAIMS may name renounced claims; see Observability. |
| **Repo location** | **`C:\Projects\chronicle-kit`** | User decision (final). |
| **Licensing** | **Placeholder in PR1** (`LICENSE` deferred or `UNLICENSED` note until user picks) | Still open — does not block code PRs. |
| **Mint ranks** | All skills **`Basic`** in v0 | No RNG rank rolls until content needs them. |
| **Mint extra skills** | **No interlink sampling in v0** | Skill set = occupation skills ∪ full prereq closure only. |
| **Missing prereqs** | **Fail-closed** (`MintError` / validate error) | No silent drop. |
| **Body templates ownership** | Loaded by **`chronicle_join::BodyTemplatePack`** (or shared `content` types in join); `vital_graph` only receives constructed `BodyState` / numeric structs | Vitals never opens skill JSON; templates are spawn-time. |

---

## Proposed Design

### High-level architecture

```mermaid
flowchart TB
  subgraph Content["data/ (content SoR)"]
    PackMeta[pack.json content_version]
    Eras[eras/*.json]
    Skills[skills/*.json]
    Occ[occupations/*.json]
    Bodies[body_templates/*.json]
    Foods[foods/*.json]
    Schema[schema/*.schema.json]
  end

  subgraph EraSkills["crate: era_skills"]
    LoadE[ContentPack load + validate]
    Graph[Skill / occupation graph]
    Mint[mint]
    Profile[Profile]
    Browse[list/get accessors]
  end

  subgraph Vital["crate: vital_graph"]
    Body[BodyState channels]
    Rules[Passive rules]
    Act["apply(Action numerics)"]
    Tick[tick n passive only]
  end

  subgraph Join["crate: chronicle_join"]
    Spawn[spawn]
    Map[tag → rate multipliers]
    Caps[ActionAllowList build]
    FoodRes[optional food resolve helper]
  end

  subgraph Host["examples/mint_and_tick"]
    H[resolve food → Eat; enforce allow-list]
  end

  Schema --> LoadE
  PackMeta --> LoadE
  Eras --> LoadE
  Skills --> LoadE
  Occ --> LoadE
  LoadE --> Browse
  LoadE --> Graph
  Graph --> Mint
  Mint --> Profile
  Profile --> Spawn
  Bodies --> Spawn
  Spawn --> Body
  Spawn --> Caps
  Caps -.->|advisory| H
  Foods --> FoodRes
  FoodRes --> H
  H --> Act
  Body --> Tick
  Act --> Body
  Rules --> Tick
```

### Separation of concerns

| Crate | Job | When it runs | Mutates |
|-------|-----|--------------|---------|
| **`era_skills`** | Who is this person? Catalog + mint | Creation / retrain | Outputs new `Profile` (content immutable) |
| **`vital_graph`** | Channel dynamics | Every apply / tick | `BodyState` only; **no** content IDs |
| **`chronicle_join`** | Profile → body + allow-list; optional food resolve | Spawn (and re-spawn) | Creates `BodyState`; does not tick |

### Vertical slice sequence (normative)

```mermaid
sequenceDiagram
  participant App as mint_and_tick
  participant ES as era_skills
  participant J as chronicle_join
  participant VG as vital_graph

  App->>ES: ContentPack::load_dir(data/)
  App->>ES: mint(NEO, 42, default)
  ES-->>App: Profile
  App->>J: BodyTemplatePack::load_dir + spawn(profile, humanoid_default)
  J-->>App: BodyState + ActionAllowList
  App->>App: assert allow_list.permits(Eat)
  App->>J: resolve_food(food_grain) → Eat numerics
  App->>VG: body.apply(Eat { hunger_relief: 20, thirst_relief: 0, stamina_gain: 5 })
  App->>VG: body.apply(TakeDamage { amount: 10 })
  App->>VG: body.tick(10)
  VG-->>App: BodyState'
  App->>App: compare to mint_tick_golden.json
```

### Module layout (proposed repo)

```text
C:\Projects\chronicle-kit\
├── Cargo.toml                 # workspace; pin rand, rand_chacha
├── README.md
├── LICENSE*                   # deferred until license Open Question resolved (PR1 note OK)
├── CLAIMS.md
├── docs/
│   ├── design.md
│   └── content-port.md
├── data/
│   ├── pack.json              # { "content_version": "0.1.0" }
│   ├── schema/
│   │   ├── skill.schema.json
│   │   ├── occupation.schema.json
│   │   ├── era.schema.json
│   │   ├── body_template.schema.json
│   │   ├── food.schema.json
│   │   └── golden.schema.json
│   ├── eras/neo.json
│   ├── skills/neo_skills.json
│   ├── occupations/neo_occupations.json
│   ├── body_templates/humanoid_default.json
│   ├── foods/food_grain.json
│   └── fixtures/mint_tick_golden.json
├── crates/
│   ├── era_skills/
│   ├── vital_graph/
│   └── chronicle_join/
├── examples/
│   └── mint_and_tick/
├── tools/
│   └── validate_content/
└── .github/workflows/ci.yml
```

---

### `era_skills` design

#### ID slug rule (port + schema)

```text
skill_id = "skill_" + slug(display_name)
job_id   = "job_"   + slug(display_name)

slug(s):
  1. Take substring before first " (" if parenthetical present
     e.g. "Animal Domestication (for manure fertilizer)" → "Animal Domestication"
  2. lowercase
  3. replace non [a-z0-9] runs with single underscore
  4. trim underscores
  → skill_animal_domestication
```

Pattern (JSON Schema): `"^skill_[a-z0-9_]+$"` / `"^job_[a-z0-9_]+$"`.

#### Schema field lists (v0 — required vs optional)

**`data/pack.json`**

| Field | Required | Type |
|-------|----------|------|
| `content_version` | yes | semver string |

**Skill** (`additionalProperties: false`)

| Field | Required | Notes |
|-------|----------|-------|
| `id` | yes | `^skill_[a-z0-9_]+$` |
| `name` | yes | display |
| `era` | yes | e.g. `NEO` |
| `category` | yes | closed enum v0: `resource_procurement`, `tool_processing`, `shelter_protection`, `social_knowledge`, `other` |
| `description` | yes | string |
| `prerequisites` | yes | array of skill ids (may be empty) |
| `interlinks` | yes | array of skill ids (may be empty); **not used by mint in v0** but validated ⊆ skill set |
| `progression` | yes | object with `basic`, `intermediate`, `advanced` strings |
| `biome_tags` | no | array; closed vocab v0: `river_valley`, `arid_plain`, `grassy_plain`, `coastal`, `woodland`, `mountain`, `general` |
| `simulation` | no | `{ food_yield_bonus?: number, assign_weight_hint?: number }` |
| `provenance` | no | `{ source?: string, historical_sites?: string[] }` |

**Deferred optional prose (not in v0 required schema):** `ethical_considerations`, `time_mastery`, `historical_trades`, `risks_mitigations`, `bootstrap_potential`, free-text `simulation_notes`. May be added later as optional string fields without breaking mint.

**Occupation**

| Field | Required | Notes |
|-------|----------|-------|
| `id` | yes | `^job_[a-z0-9_]+$` |
| `era` | yes | |
| `name` | yes | |
| `skill_ids` | yes | non-empty; **must ⊆ skill set** (closed-world) |
| `historical` | yes | short text |
| `tags` | yes | array; closed vocab v0 includes: `laborer`, `food`, `generalist`, `craft`, `scholar`, `hunter` (extensible via vocab file later) |
| `category_code` | no | string metadata (NAICS-inspired) |
| `subcategory_code` | no | string |
| `weight` | no | **absent in v0** — uniform pick after sort by id |

**Era**

| Field | Required | Notes |
|-------|----------|-------|
| `id` | yes | `^[A-Z]{2,4}$` e.g. `NEO` |
| `name` | yes | |
| `description` | yes | |
| `default_body_template` | yes | e.g. `humanoid_default` |

**No** era-level `content_version` in v0.

#### Closed-world NEO seed inventory (PR3 target)

Source reality: ~9 fully written skills in `skill-tree.json`; occupations often name stub skills. v0 ships **only complete records**.

**Skills (minimum set — expand only with full fields):**

| id | name (source) | notes |
|----|---------------|-------|
| `skill_gathering_edible_plants` | Gathering Edible Plants | may need authored record if only referenced as prereq |
| `skill_hunting_small_game` | Hunting Small Game | prereq for domestication |
| `skill_early_plant_cultivation` | Early Plant Cultivation | fully written in source |
| `skill_animal_domestication` | Animal Domestication | fully written |
| `skill_root_digger` | Root Digger | fully written |
| `skill_ground_stone_tools` | Ground Stone Tools | fully written |
| `skill_bone_tool_polishing` | Bone Tool Polishing | fully written |
| `skill_knapping_stone_tools` | Knapping Stone Tools | prereq for ground stone — author if missing |
| `skill_bone_antler_carving` | Bone/Antler Carving | prereq for polishing — author if missing |

*Port rule:* if a prereq is named but not fully written in source, **author a minimal complete skill record** (description + empty interlinks + progression stubs) rather than leaving a dangling id. Do **not** port comment-only skill names (Net Fisher, Berry Harvester, …) until fully written.

**Occupations (seed — only jobs whose skills ⊆ above set after prereq closure):**

| id | name | skill_ids |
|----|------|-----------|
| `job_land_steward_generalist` | Land Steward Generalist | early plant, animal domestication, root digger |
| `job_crop_experimenter` | Crop Experimenter | early plant (+ prereq gathering) |
| `job_herd_follower` | Herd Follower | animal domestication (+ hunting prereq) |
| `job_tuber_and_root_specialist` | Tuber and Root Specialist | root digger (+ gathering) |
| `job_plant_selector` | Plant Selector | early plant cultivation |

Fewer occupations is correct. **Validator hard-fails** if any `skill_ids` entry is unknown.

#### Public API (`era_skills`)

```rust
pub struct ContentPack { /* private maps: BTreeMap ids */ }

impl ContentPack {
    pub fn load_dir(path: impl AsRef<Path>) -> Result<Self, ContentError>;
    pub fn validate(&self) -> Result<(), ContentError>;
    pub fn content_version(&self) -> &str; // from pack.json

    // Browse accessors (v0 dual-funnel “catalog” surface)
    pub fn era_ids(&self) -> impl Iterator<Item = &str>;
    pub fn skill_ids(&self) -> impl Iterator<Item = &str>;
    pub fn occupation_ids_for_era(&self, era: &str) -> impl Iterator<Item = &str>;
    pub fn get_skill(&self, id: &str) -> Option<&SkillRecord>;
    pub fn get_occupation(&self, id: &str) -> Option<&OccupationRecord>;
    pub fn get_era(&self, id: &str) -> Option<&EraRecord>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    Basic,
    Intermediate,
    Advanced,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfileProvenance {
    /// Always "mint" in v0
    pub kind: String,
    /// ISO-8601 optional; examples may omit (null) for golden stability
    pub minted_at: Option<String>,
    /// Pack content_version copied at mint
    pub content_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MintConstraints {
    pub occupation_id: Option<String>,
    pub required_skill_ids: Vec<String>,
    pub forbidden_skill_ids: Vec<String>,
    pub biome_tag: Option<String>, // reserved; unused by mint algorithm v0
    pub max_skills: Option<usize>, // reserved; unused in v0 (no extra sampling)
}

impl Default for MintConstraints {
    fn default() -> Self { /* all None / empty */ }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub era_id: String,
    pub occupation_id: String,
    /// Sorted ascending by id (canonical order for goldens)
    pub skill_ids: Vec<String>,
    pub skill_ranks: BTreeMap<String, Rank>,
    /// Sorted unique tags from occupation
    pub tags: Vec<String>,
    pub seed: u64,
    pub content_version: String,
    pub provenance: ProfileProvenance,
}

pub fn mint(
    pack: &ContentPack,
    era_id: &str,
    seed: u64,
    constraints: &MintConstraints,
) -> Result<Profile, MintError>;
```

#### Mint algorithm (v0 — normative, 1:1 with tests)

```text
INPUT: pack, era_id, seed, constraints
RNG: ChaCha8Rng::seed_from_u64(seed)   // seed-only; no content_version mix

1. era = pack.get_era(era_id).ok_or(UnknownEra)?

2. eligible = all occupations where occupation.era == era_id
   if constraints.occupation_id is Some(id):
       eligible = eligible.filter(|o| o.id == id)
   if constraints.required_skill_ids non-empty:
       // v0 NORMATIVE (single rule): eligibility uses DIRECT occupation.skill_ids only.
       // required ⊆ o.skill_ids  — do NOT expand prereq_closure here.
       // Requiring a skill that appears only as a prereq of an occupation skill
       // (not listed on the job) is a caller miss → occupation not eligible
       // (may yield NoEligibleOccupation). Full prereq closure is step 4 only.
       eligible = eligible.filter(|o| required ⊆ o.skill_ids)
   if constraints.forbidden_skill_ids non-empty:
       // Pre-pick: forbid if listed on occupation's direct skill_ids.
       // Post-pick (step 5): also fail if forbidden appears in full closure.
       eligible = eligible.filter(|o| o.skill_ids is disjoint from forbidden)
   sort eligible by occupation.id ASC
   if eligible.is_empty() → MintError::NoEligibleOccupation

3. pick occupation:
   // v0: uniform, no weight field
   idx = rng.gen_range(0..eligible.len())   // using Rng::gen_range on sorted slice
   occ = eligible[idx]

4. skill closure (fail-closed):
   start = occ.skill_ids (as set)
   queue = start skills
   while queue:
       s = pop (deterministic: always pop min id from BTreeSet worklist)
       for p in skill(s).prerequisites sorted ASC:
           if p not in pack → MintError::MissingSkill(p)
           add p to closure and worklist
   if any skill in start missing → MintError::MissingSkill
   // no cycle among prereqs: ContentPack::validate already errors on cycles;
   // mint may re-check and error MintError::Cycle

5. Post-pick constraint checks on full closure:
   if any forbidden_skill_ids is in closure → MintError::ForbiddenSkill
   if any required_skill_ids is NOT in closure → MintError::RequiredSkillMissing
   // Note: with step-2 direct-only filter, required ⊆ occ.skill_ids ⊆ closure,
   // so RequiredSkillMissing is defensive / future-proof only in v0.

6. ranks: for each skill_id in closure sorted ASC: rank = Basic
   // no RNG rank rolls in v0

7. tags = occ.tags sorted unique ASC

8. return Profile {
     era_id,
     occupation_id: occ.id,
     skill_ids: closure sorted ASC,
     skill_ranks,
     tags,
     seed,
     content_version: pack.content_version(),
     provenance: ProfileProvenance {
       kind: "mint",
       minted_at: None,  // v0 goldens: always None so wall-clock cannot break fixtures
       content_version: pack.content_version().into(),
     }
   }
```

**Not in v0 mint:** interlink sampling, biome weighting, `max_skills` trimming, occupation `weight` field.

---

### `vital_graph` design

#### Channels (v0)

| Channel | Range | Passive rule (per tick) |
|---------|-------|------------------------|
| `health` | 0..=max_health | No passive regen; if `hunger >= hunger_damage_threshold`, subtract `starvation_health_damage` |
| `stamina` | 0..=max_stamina | `+= stamina_regen_per_tick` |
| `hunger` | 0..=max_hunger | `+= hunger_per_tick` (higher = hungrier) |
| `thirst` | 0..=max_thirst | `+= thirst_per_tick` |
| `fatigue` | 0..=max_fatigue | `+= fatigue_per_tick` |

#### Salvaged patterns → game form

| TSTN (leave branding) | vital_graph (keep shape) |
|-----------------------|---------------------------|
| Multi-field token balances | `Channels` as `f64` |
| Rate-based transfer | `Action` numeric transfers |
| Damping / burn | PassiveRates + starvation rule |
| Coupling matrix | Sparse cross-channel rules table |
| Scenario JSON | body_templates / foods (loaded outside crate) |
| Seeded runs | spawn rolls in join |
| Monitors | optional tick snapshots |
| init / step / models | body / step / actions / rules |

**Not ported:** complex amplitudes, phase, Minkowski, advanced/retarded reverse graph, petgraph chains.

#### Public API (`vital_graph`)

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Channels {
    pub health: f64,
    pub stamina: f64,
    pub hunger: f64,
    pub thirst: f64,
    pub fatigue: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChannelLimits {
    pub max_health: f64,
    pub max_stamina: f64,
    pub max_hunger: f64,
    pub max_thirst: f64,
    pub max_fatigue: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PassiveRates {
    pub hunger_per_tick: f64,
    pub thirst_per_tick: f64,
    pub fatigue_per_tick: f64,
    pub stamina_regen_per_tick: f64,
    pub starvation_health_damage: f64,
    pub hunger_damage_threshold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BodyState {
    pub channels: Channels,
    pub limits: ChannelLimits,
    pub rates: PassiveRates,
    pub alive: bool,
    pub tick: u64,
}

/// Pure numeric actions only. No food_id, no source string.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Action {
    Eat {
        hunger_relief: f64,
        thirst_relief: f64,
        stamina_gain: f64,
    },
    TakeDamage {
        amount: f64,
    },
    Rest {
        fatigue_relief: f64,
        stamina_gain: f64,
    },
}

impl BodyState {
    /// Instantaneous channel mutation, then clamp_all, then death check.
    /// Does NOT run passive rates. Does NOT consult ActionAllowList.
    /// If !alive, returns Err(VitalError::Dead) and leaves state unchanged
    /// (except: TakeDamage/Eat on already-dead — still Err).
    pub fn apply(&mut self, action: &Action) -> Result<(), VitalError>;

    /// Runs passive + cross-channel rules exactly n times.
    /// Does NOT accept or apply Actions.
    /// If !alive at entry, returns Err(Dead) without advancing.
    /// If death occurs mid-loop, sets alive=false, still completes remaining
    /// iterations only if health rule requires — v0: **stop early** on death
    /// (no further passive ticks after alive=false).
    pub fn tick(&mut self, n: u64) -> Result<(), VitalError>;

    pub fn clamp_all(&mut self);
}
```

#### `apply` semantics (normative)

```text
if !self.alive → return Err(Dead)

match action:
  Eat { h, t, s }:
    hunger  = max(0, hunger - h)
    thirst  = max(0, thirst - t)
    stamina = stamina + s
  TakeDamage { amount }:
    health = health - amount   // amount must be >= 0; else Err(InvalidAction)
  Rest { f, s }:
    fatigue = max(0, fatigue - f)
    stamina = stamina + s

clamp_all()  // each channel to [0, max_*]
if health <= 0:
  health = 0
  alive = false
Ok(())
```

Multiple `apply` calls between ticks **stack** with no passive rates between them.

#### `tick` semantics (normative)

```text
if !self.alive → return Err(Dead)
for _ in 0..n:
  hunger  += hunger_per_tick
  thirst  += thirst_per_tick
  fatigue += fatigue_per_tick
  stamina += stamina_regen_per_tick
  if hunger >= hunger_damage_threshold:
    health -= starvation_health_damage
  clamp_all()
  self.tick += 1
  if health <= 0:
    health = 0
    alive = false
    return Ok(())   // early stop; tick counter reflects steps completed
Ok(())
```

**Golden path order (fixed):** `apply(Eat) → apply(TakeDamage { 10.0 }) → tick(10)`.

#### Concrete body template: `data/body_templates/humanoid_default.json`

```json
{
  "id": "humanoid_default",
  "limits": {
    "max_health": 100.0,
    "max_stamina": 100.0,
    "max_hunger": 100.0,
    "max_thirst": 100.0,
    "max_fatigue": 100.0
  },
  "rates": {
    "hunger_per_tick": 1.0,
    "thirst_per_tick": 0.5,
    "fatigue_per_tick": 0.25,
    "stamina_regen_per_tick": 1.0,
    "starvation_health_damage": 0.5,
    "hunger_damage_threshold": 90.0
  },
  "starting": {
    "health": { "min": 100.0, "max": 100.0 },
    "stamina": { "min": 80.0, "max": 100.0 },
    "hunger": { "min": 20.0, "max": 40.0 },
    "thirst": { "min": 10.0, "max": 30.0 },
    "fatigue": { "min": 0.0, "max": 10.0 }
  },
  "tag_multipliers": {
    "laborer": {
      "fatigue_per_tick": 1.1,
      "stamina_regen_per_tick": 1.05,
      "max_health": 1.0
    },
    "food": {
      "hunger_per_tick": 0.95
    },
    "generalist": {},
    "scholar": {
      "fatigue_per_tick": 0.9,
      "stamina_regen_per_tick": 0.95
    },
    "craft": {},
    "hunter": {
      "max_stamina": 1.05
    }
  }
}
```

**Starting roll:** for each channel, `value = min + (max-min) * u` where `u` is `rng.gen::<f64>()` in `[0,1)` from spawn RNG (ChaCha8Rng). If min==max, constant (health always 100 with this template).

#### Concrete food: `data/foods/food_grain.json`

```json
{
  "id": "food_grain",
  "name": "Grain ration",
  "effects": {
    "hunger_relief": 20.0,
    "thirst_relief": 0.0,
    "stamina_gain": 5.0
  },
  "required_action_kind": "eat"
}
```

`chronicle_join::resolve_food(pack, "food_grain") → Action::Eat { … }` copies `effects` fields. **`vital_graph` never opens this file.**

---

### Join: `chronicle_join` / `spawn`

#### Types

```rust
/// Which abstract action kinds the profile may use. Host enforces.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActionAllowList {
    /// Canonical kinds: "eat", "take_damage", "rest"
    pub kinds: BTreeSet<String>,
}

impl ActionAllowList {
    pub fn permits_kind(&self, kind: &str) -> bool {
        self.kinds.contains(kind)
    }
}

/// v0 allow-list policy:
/// - always includes "take_damage" (world can harm anyone)
/// - includes "eat" if profile.tags contains "food" OR any skill_id in
///   FOOD_SKILL_IDS constant set (see mapping)
/// - includes "rest" always
/// BodyState::apply does not read this.

#[derive(Debug, Clone)]
pub struct BodyTemplatePack { /* id -> BodyTemplate */ }

impl BodyTemplatePack {
    pub fn load_dir(path: impl AsRef<Path>) -> Result<Self, JoinError>;
    pub fn get(&self, id: &str) -> Option<&BodyTemplate>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BodyTemplate {
    pub id: String,
    pub limits: ChannelLimits,
    pub rates: PassiveRates,
    pub starting: StartingRanges,
    pub tag_multipliers: BTreeMap<String, RateMultipliers>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartingRanges {
    pub health: MinMax,
    pub stamina: MinMax,
    pub hunger: MinMax,
    pub thirst: MinMax,
    pub fatigue: MinMax,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinMax { pub min: f64, pub max: f64 }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RateMultipliers {
    pub fatigue_per_tick: Option<f64>,
    pub stamina_regen_per_tick: Option<f64>,
    pub hunger_per_tick: Option<f64>,
    pub thirst_per_tick: Option<f64>,
    pub max_health: Option<f64>,
    pub max_stamina: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct FoodPack { /* id -> FoodDef */ }

impl FoodPack {
    pub fn load_dir(path: impl AsRef<Path>) -> Result<Self, JoinError>;
}

pub fn resolve_food(foods: &FoodPack, food_id: &str) -> Result<Action, JoinError>;

pub struct SpawnConfig {
    pub template_id: String,
    /// Default: use profile.seed
    pub vital_seed: Option<u64>,
}

pub struct Spawned {
    pub profile: Profile,
    pub body: BodyState,
    pub allowed_actions: ActionAllowList,
}

pub fn spawn(
    templates: &BodyTemplatePack,
    profile: &Profile,
    config: &SpawnConfig,
) -> Result<Spawned, JoinError>;
```

Note: `spawn` does **not** require `ContentPack` if multipliers/tags already sit on `Profile`. Optional overload may take pack for skill lookups when building allow-list from skill ids.

#### Spawn algorithm (normative)

```text
template = templates.get(config.template_id).ok_or(UnknownTemplate)?
rng = ChaCha8Rng::seed_from_u64(config.vital_seed.unwrap_or(profile.seed))

limits = template.limits
rates  = template.rates

// Apply tag multipliers in tag sorted ASC order (deterministic product)
for tag in profile.tags sorted ASC:
  if let Some(m) = template.tag_multipliers.get(tag):
    rates.fatigue_per_tick *= m.fatigue_per_tick.unwrap_or(1.0)
    rates.stamina_regen_per_tick *= m.stamina_regen_per_tick.unwrap_or(1.0)
    rates.hunger_per_tick *= m.hunger_per_tick.unwrap_or(1.0)
    rates.thirst_per_tick *= m.thirst_per_tick.unwrap_or(1.0)
    limits.max_health *= m.max_health.unwrap_or(1.0)
    limits.max_stamina *= m.max_stamina.unwrap_or(1.0)

// Roll starting channels (order: health, stamina, hunger, thirst, fatigue)
channels.health  = lerp(template.starting.health,  rng.gen::<f64>())
channels.stamina = lerp(template.starting.stamina, rng.gen::<f64>())
... same for hunger, thirst, fatigue
clamp to limits
alive = channels.health > 0
tick = 0

// Allow-list
kinds = {"take_damage", "rest"}
FOOD_SKILLS = {
  skill_early_plant_cultivation,
  skill_root_digger,
  skill_gathering_edible_plants,
  skill_animal_domestication
}
if profile.tags contains "food" OR profile.skill_ids intersects FOOD_SKILLS:
  kinds.insert("eat")

return Spawned { profile clone, body, allowed_actions: ActionAllowList { kinds } }
```

#### Worked example: Land Steward, seed 42

Assume content has `job_land_steward_generalist` with tags `["food","generalist","laborer"]` and skills as above. With **default constraints**, eligible occupations sorted by id; ChaCha8Rng(42) picks some occupation (golden records exact id).

For spawn with `vital_seed = 42` and `humanoid_default`:

| Step | Result |
|------|--------|
| Tags | `food`, `generalist`, `laborer` |
| Rate mults | laborer: fatigue×1.1, stamina_regen×1.05; food: hunger×0.95; generalist: no-op |
| Effective rates | hunger_per_tick=0.95, thirst=0.5, fatigue=0.275, stamina_regen=1.05, starvation same |
| Allow-list | `eat`, `rest`, `take_damage` |
| Starting health | 100.0 (min=max) |
| Starting others | rolled from ChaCha8 stream — **exact values live in golden fixture**, not hand-waved here |

Hand-checkable post-action delta for golden authoring:

```text
// After spawn, suppose hunger=H0, health=100, stamina=S0
apply Eat {20, 0, 5}:  hunger=H0-20, stamina=S0+5
apply TakeDamage {10}: health=90
tick 10:
  hunger += 10 * 0.95   // if no tag mult change mid-way
  thirst += 10 * 0.5
  fatigue += 10 * 0.275
  stamina += 10 * 1.05
  // starvation if hunger ever >= 90 after a step
```

---

### Golden fixtures & determinism

#### PRNG lock

- Crate: `rand_chacha` with **`ChaCha8Rng`**
- Init: `ChaCha8Rng::seed_from_u64(seed)`
- Workspace pins versions in `Cargo.lock`; CI uses `--locked`
- Mint and spawn each create **fresh** RNG from their seed (spawn does not continue mint’s stream)

#### Golden payload schema (`data/fixtures/mint_tick_golden.json`)

```json
{
  "schema_version": 1,
  "inputs": {
    "era_id": "NEO",
    "seed": 42,
    "constraints": {},
    "template_id": "humanoid_default",
    "food_id": "food_grain",
    "take_damage_amount": 10.0,
    "tick_count": 10,
    "content_version": "0.1.0"
  },
  "expected": {
    "profile": { "...": "full Profile object" },
    "body_after": {
      "channels": { "health": 0.0, "stamina": 0.0, "hunger": 0.0, "thirst": 0.0, "fatigue": 0.0 },
      "alive": true,
      "tick": 10
    }
  },
  "compare": {
    "f64_abs_epsilon": 1e-9,
    "f64_rel_epsilon": 0.0
  }
}
```

**Compare rules:**

| Type | Rule |
|------|------|
| string, bool, u64, Rank, ids | exact equality |
| f64 channels / rates | `abs(a-b) <= 1e-9` |
| Profile skill_ids order | exact vec equality (canonical sort) |

**Multi-OS:** CI runs on Linux + Windows if available; epsilon policy means bit-identity is **not** required. If a platform diverges beyond epsilon, treat as bug.

#### Regeneration

```text
cargo run -p mint_and_tick -- --write-golden
  → overwrites data/fixtures/mint_tick_golden.json

cargo test -p chronicle_join golden_mint_tick
  → loads fixture; runs mint→spawn→apply→tick; asserts

Only regenerate when intentional content/algorithm change; same PR updates fixture.
```

Greenline-style: checked-in vectors + generator path; never hand-edit floats without re-run.

---

### Content validation (CI)

1. Strict JSON parse (reject `//`, trailing commas).
2. JSON Schema validate all content types (`additionalProperties: false`).
3. **Closed-world:** occupation `skill_ids` ⊆ skills; prereqs/interlinks ⊆ skills (**error**, not warn).
4. Prerequisite DAG: **error on cycles**.
5. Id pattern checks; unique ids across files.
6. Pack `content_version` present.
7. Golden fixture schema validate (structure); full mint/tick compare in tests.
8. **Banned-term grep (marketing surface only)** — see Observability for full scope.
   Fail if match `(?i)LIGO|GW170817|Wheeler.?Feynman|first.principles|graviton` in:
   - `README.md`
   - crate `**/src/**/*.rs` module-level / doc comments that ship as rustdoc (practically: `crates/*/src/lib.rs` and public `//!` / `///` in `src/`)
   **Exempt (must not fail CI):** `CLAIMS.md` (may name renounced claims), entire `docs/**`, `data/**`, test sources, this design doc, changelogs that quote archives.
   Rationale: honest S-tier CLAIMS must be allowed to write “do not claim GW170817 …” without grepping itself red.

---

### Example: `mint_and_tick` (normative)

```rust
fn main() -> Result<()> {
    let pack = ContentPack::load_dir("data")?;
    let templates = BodyTemplatePack::load_dir("data/body_templates")?;
    let foods = FoodPack::load_dir("data/foods")?;

    let profile = mint(&pack, "NEO", 42, &MintConstraints::default())?;
    let Spawned { mut body, allowed_actions, .. } = spawn(
        &templates,
        &profile,
        &SpawnConfig {
            template_id: "humanoid_default".into(),
            vital_seed: None, // use profile.seed == 42
        },
    )?;

    assert!(allowed_actions.permits_kind("eat"));
    let eat = resolve_food(&foods, "food_grain")?;
    body.apply(&eat)?;
    body.apply(&Action::TakeDamage { amount: 10.0 })?;
    body.tick(10)?;

    // compare profile + body to golden (or --write-golden)
    Ok(())
}
```

### Scale & performance (v0 targets)

| Metric | Target |
|--------|--------|
| Skills | ~8–15 complete NEO skills (closed world) |
| Occupations | ~5–10 jobs whose skills ⊆ set |
| Mint latency | < 5 ms cold |
| Tick throughput | ≥ 1e6 body-ticks/sec single-threaded |
| Content pack | < 1 MB JSON |

---

## API / Interface Changes

Greenfield. Comparative:

| Concern | Old (do not ship) | New |
|---------|-------------------|-----|
| Identity | Informal JSON in Godot-entangled tree | `era_skills::mint` → `Profile` |
| Runtime | `TstnGraph` + field tensors | `BodyState` + pure-numeric `Action` |
| Food / items | N/A | `foods/*.json` → resolved **outside** vitals |
| Init | spacetime chain JSON | `ContentPack` + `BodyTemplatePack` + `spawn` |
| Channels | em/strong/weak/higgs/grav | health/stamina/hunger/thirst/fatigue |

---

## Data Model Changes

### Migration from era-skills-engine

| Source | Target | Transform |
|--------|--------|-----------|
| Nested skill categories | Flat `neo_skills.json` | slug ids; strip parentheticals for name match |
| Occupations `skills: ["Name"]` | `skill_ids` | name→id map; **drop jobs** that need unported stubs |
| Skill-tree `//` comments | Removed | Port only fully authored skills (+ minimal prereq authors) |
| Occupations JSON | Mostly already strict JSON | No comment strip needed |
| Verbose prose fields | Optional / deferred | See schema required list |
| Category NAICS codes | optional `category_code` | metadata only |

### Migration from TSTN

Patterns only; rewrite tests for eat/damage/hunger. No binary compatibility.

### Content versioning

- **Pack-level only** (`data/pack.json`).
- Profile stores `content_version` at mint for audit.
- Breaking content → bump version **and** regenerate golden in same PR.
- RNG does **not** mix version (seed-only).

---

## Alternatives Considered

### 1. Monolith vs dual (+join) crates

| | Monolith | Dual + `chronicle_join` |
|--|----------|-------------------------|
| Pros | Faster scaffold | Clear SoR; mint-only or vitals-only deps |
| Cons | Bleed | More boilerplate |
| **Decision** | | **Dual + join** |

### 2. Embed vitals inside era_skills vs separate

| **Decision** | **Separate** — tick never loads skill JSON |

### 3. Rust vs TypeScript vs multi-lang

| **Decision** | **Rust core v0** |

### 4. petgraph multi-entity vs single BodyState

| **Decision** | **Single BodyState v0** |

### 5. Fixed-point vs f64

| **Decision** | **f64 + abs epsilon 1e-9** on goldens |

### 6. Fresh repo vs continue era-skills-engine

| **Decision** | **Fresh repo** |

### 7. Content format: JSON vs RON/TOML

| | Strict JSON | RON |
|--|-------------|-----|
| Pros | Greenline parity; universal validators; non-Rust tools | Idiomatic Rust game tooling; comments allowed in RON |
| Cons | No comments (by design) | Extra ecosystem; weaker shared CI with JSON Schema culture |
| **Decision** | **Strict JSON for v0 data/** | RON may be an import source later, not SoR |

### 8. Action application: pure enum `apply` vs command-buffer replay log

| | `BodyState::apply(&Action)` | Command buffer / event log |
|--|----------------------------|----------------------------|
| Pros | Simple; pure; matches v0 slice | Full replay, networking later |
| Cons | Host owns history | More machinery |
| **Decision** | **Pure enum apply** | Host may record actions externally if needed |

### 9. Action resolution Model A vs B

| | A: resolve outside vitals | B: `Eat { food_id }` inside vitals |
|--|---------------------------|-------------------------------------|
| Pros | Vitals pure; easy unit tests | Single call site |
| Cons | Host/join does lookup | Vitals loads content; couples domains |
| **Decision** | **Model A** | |

---

## Security & Privacy Considerations

v0 is a **local library**.

| Threat | Severity | Mitigation |
|--------|----------|------------|
| Malicious content JSON path traversal | Medium | Load only under content root |
| Pathological graphs | Medium | Cycle detection; max node counts in validate |
| Future multiplayer untrusted content | High (later) | Out of v0 |
| PII | None | Fictional game data |
| Supply chain | Low–Med | Minimal deps; lockfile; pin rand_chacha |

---

## Observability

| Layer | v0 approach |
|-------|-------------|
| Logging | optional `tracing` feature |
| Tick monitors | optional snapshots |
| CI | `cargo test --locked`, clippy `-D warnings`, `validate_content`, golden test, **banned-term grep (scoped)** |
| Claims | `CLAIMS.md` S-tier; may *name* forbidden claims to renounce them; README links; Implementation cheat sheet |

**Banned-term CI (normative scope):**

| In scope (fail on hit) | Out of scope (exempt) |
|------------------------|------------------------|
| `README.md` | `CLAIMS.md` |
| `crates/*/src/**/*.rs` rustdoc / module docs (`//!`, `///`) | `docs/**` (including design, prior-art, content-port) |
| | `data/**`, tests, examples’ long comments if needed |
| | `CHANGELOG.md` / archive quotes |

Tokens (case-insensitive): `LIGO`, `GW170817`, `Wheeler-Feynman`, `Wheeler–Feynman`, `first principles` / `first-principles`, `graviton`.

Purpose: keep **product marketing** (README + public crate docs) free of physics overclaim language. Purpose is **not** to ban honesty documentation that lists renounced claims.

---

## Rollout Plan

### Feature flags

| Feature | Default | Purpose |
|---------|---------|---------|
| `tracing` | off | Structured logs |
| `serde` | on | JSON I/O |
| `mana` | **off** (v0) | Magic systems **later** into vitals as optional pack/feature; **not v0**. Hard-historical content does not enable mana. |

### Staged delivery

Scaffold → schemas/templates shells → closed NEO content → load/browse → mint → vitals → foods/templates fill → join → golden → docs → tag `v0.1.0`.

### Rollback

Golden failure blocks merge. Pin crate versions. No prod service.

### Risks

| Risk | Severity | Mitigation |
|------|----------|------------|
| Porting skill stubs | High | Closed-world inventory; fail CI on dangling skill_ids |
| Action model drift | High | Model A locked; pure numerics only in vital_graph |
| Physics language leak | High | Banned-term CI + CLAIMS |
| HashMap nondeterminism | Med | BTree* only for RNG-affecting iteration |
| f64 multi-OS noise | Low | 1e-9 abs epsilon |
| Scope creep engines/MMO | High | Non-goals; PR rejection |

---

## Open Questions

### Resolved (user product decisions — final)

| Topic | Decision |
|-------|----------|
| **Repository name / path** | **chronicle-kit** at `C:\Projects\chronicle-kit` |
| **Language** | **Rust** Cargo workspace |
| **Tone** | **Hard-historical education**; expand over time through modern tech, skills, and occupations |
| **Mana / magic** | **No in v0** — feature-gated off; magic systems later into `vital_graph` as optional pack/feature only |

### Still open

1. **License** — MIT, Apache-2.0, dual, proprietary. PR1 uses placeholder until decided.
2. **Public remote** — GitHub org/user/visibility when ready.
3. **Post-v0 first consumer** — CLI, Bevy, Godot GDExtension, Python — packaging only (does not affect v0 core).

**Closed by prior design revs (no longer open):** seed mixing = seed-only; action model = A; RNG = ChaCha8Rng; join crate name = `chronicle_join`; f64 epsilon = 1e-9 abs; mint ranks = all Basic; no interlink sampling; pack-level content_version; allow-list host-advisory; required_skill_ids = direct skill_ids only; banned-term CI excludes CLAIMS.md/docs.

---

## References

| Resource | Path / note |
|----------|-------------|
| **This design (canonical copy)** | `C:\Projects\designs\era-skills-vitals-design.md` |
| **Target repo** | `C:\Projects\chronicle-kit` (scaffold PR1) |
| Era skills data | `C:\Projects\World-Building\era-skills-engine\data\occupations\occupations.json` (comment-free), `data\skills\skill-tree.json` (// stubs) |
| Comment-laden tree | `C:\Projects\World-Building\era-skills-engine\skills-tree.json` |
| TSTN salvage / transition / claims / postmortem | `C:\tstn_engine\` |
| TSTN patterns | `src\models.rs`, `stepper.rs`, `init.rs` |
| Greenline design + validate + schema | `C:\Users\micha\greenline-plants\docs\design.md`, `scripts\validate-content.ts`, `data\schema\plant.schema.json` |

---

## PR Plan

Each PR leaves **`cargo test --locked` + content validate** green on `main`. Independently reviewable.

### PR1 — Workspace scaffold, CLAIMS, CI skeleton

- **Title:** `chore: scaffold Cargo workspace, crates stubs, CI, CLAIMS`
- **Files:** workspace `Cargo.toml` (pin `rand`, `rand_chacha`); stub crates `era_skills`, `vital_graph`, `chronicle_join`; README; CLAIMS.md; CI (`test --locked`, clippy, fmt, **banned-term grep on README + crate rustdoc only — not CLAIMS.md / docs/**`); LICENSE placeholder note; `.gitignore`
- **Dependencies:** none
- **Description:** Scaffold under `C:\Projects\chronicle-kit`. Fresh branding (**chronicle-kit**); empty modules. No content yet. License file optional until license Open Question decided. CLAIMS may mention renounced physics terms; CI must not false-positive on it.

### PR2 — Content schemas + pack.json + template/food shells + validator

- **Title:** `feat(content): JSON schemas, validate_content, pack meta, empty shells`
- **Files:** all `data/schema/*` (skill, occupation, era, body_template, food, golden); `data/pack.json`; minimal `eras/neo.json`; empty arrays OK for skills/jobs **or** single stub records that pass schema; `humanoid_default.json` **full sample** (as in design); `food_grain.json`; `tools/validate_content`; CI validate job
- **Dependencies:** PR1
- **Description:** Schemas include id patterns, `additionalProperties: false`, required lists. Body template does **not** depend on vital_graph code. No mint yet.

### PR3 — Closed-world NEO seed port

- **Title:** `content(neo): closed-world seed skills and occupations`
- **Files:** `data/skills/neo_skills.json`, `data/occupations/neo_occupations.json`, `docs/content-port.md` (slug rule, inventory table, parenthetical strip)
- **Dependencies:** PR2
- **Description:** Only skills/jobs from seed inventory; every occupation skill resolves; author minimal prereq skills if needed; **do not** port // stub names. Validator closed-world hard-fail.

### PR4 — `era_skills` load, validate, browse accessors

- **Title:** `feat(era_skills): ContentPack load, DAG validate, list/get APIs`
- **Files:** `crates/era_skills/src/{content,graph,profile,error}.rs`; tests
- **Dependencies:** PR2; richer tests with PR3
- **Description:** `load_dir`, `validate`, browse methods. Catalog surface for dual-funnel v0.

### PR5 — `era_skills` deterministic mint

- **Title:** `feat(era_skills): mint with ChaCha8Rng normative algorithm`
- **Files:** `mint.rs`; unit tests: seed stability, empty eligible, missing prereq fail-closed, skill_ids sorted
- **Dependencies:** PR4, PR3
- **Description:** Implements mint algorithm exactly; all ranks Basic; no interlink sample.

### PR6 — `vital_graph` pure actions + tick

- **Title:** `feat(vital_graph): BodyState, numeric Action, apply + tick semantics`
- **Files:** vital_graph modules; unit tests for apply stack, clamp, death early-stop, starvation
- **Dependencies:** PR1 (parallel with PR3–PR5)
- **Acceptance:** Action enum is pure numerics only (Model A); no food_id; docs cite apply-then-tick order
- **Description:** Runtime half; no content dependency.

### PR7 — Join food resolve + template load (no full spawn yet optional)

- **Title:** `feat(join): BodyTemplatePack, FoodPack, resolve_food`
- **Files:** `chronicle_join` loaders; tests that food_grain → Eat {20,0,5}
- **Dependencies:** PR2 (schema/shells); PR6 for `Action` type
- **Description:** Independent of mint. May land before or after PR5.

### PR8 — `spawn` mapping + allow-list + float compare helper

- **Title:** `feat(join): spawn Profile→BodyState, ActionAllowList, f64 epsilon util`
- **Files:** `spawn.rs`, `mapping.rs`, `compare.rs` (abs 1e-9); unit tests with fixed seed starting rolls; worked Land Steward-style fixture
- **Dependencies:** PR5, PR6, PR7
- **Description:** Tag multiplier product order; host-advisory allow-list; golden compare helper ready for PR9.

### PR9 — Vertical slice example + golden fixture

- **Title:** `feat(example): mint_and_tick seed=42 + golden fixture`
- **Files:** `examples/mint_and_tick` (`--write-golden`); `data/fixtures/mint_tick_golden.json`; CI golden test
- **Dependencies:** PR8
- **Description:** **Definition of done.** Fixed order Eat → TakeDamage(10) → tick(10).

### PR10 — Docs polish, rustdoc, authoring guide

- **Title:** `docs: rustdoc, content-authoring, architecture, CHANGELOG`
- **Files:** rustdoc; `docs/content-authoring.md`; README cheat sheet; prior-art links
- **Dependencies:** PR9
- **Description:** Onboarding; archives as read-only prior art.

### PR11 — (Optional) WASM smoke + feature flags

- **Title:** `chore: wasm32 smoke build, tracing feature documented`
- **Dependencies:** PR9
- **Description:** Optional. Document that `mana` feature stays **off** / unimplemented in v0; do not enable magic channels. Skip if timeboxed.

### PR12 — (Optional) Content expand NEO only

- **Title:** `content: expand NEO closed-world set`
- **Dependencies:** PR3, PR5, PR9 (regenerate golden if mint-affecting)
- **Description:** Prefer depth in NEO; every new job stays closed-world.

---

## Implementation cheat sheet

```text
Definition of done (must not regress):
  mint(NEO, 42) → spawn(humanoid_default) → resolve food_grain → apply Eat
  → apply TakeDamage(10) → tick(10) → golden match (f64 abs eps 1e-9)

Action model A:
  vital_graph = pure numbers only
  foods/*.json resolved in chronicle_join / host

Do not:
  - Add EM/grav/phase/LIGO/GW170817/Wheeler–Feynman language to README or public rustdoc (CI grep; CLAIMS/docs exempt for renunciations)
  - Make Godot/Bevy a core dependency
  - Allow // in JSON content
  - Put tick logic or food_id inside era_skills / vital_graph content coupling
  - Claim multiplayer or public substrate in v0 README
  - Port occupation skills that do not exist as full skill records
  - Implement required_skill_ids eligibility via prereq_closure (direct skill_ids only)
  - Implement offer/counter/resolve combat before mint + vitals golden path
```

---

## Appendix A — Combat resolve (post-v0)

**Status:** Design intent only. **Not in v0 PR plan.** Does not change mint, spawn, apply, or tick for the vertical slice.

### Why this appendix exists

A natural reading of the old TSTN “forward / reverse / crystallize” multipass is a **game combat handshake**, not spacetime physics:

| Old physics label | Combat meaning (this product) |
|-------------------|-------------------------------|
| Forward pass | **Offer** — intents declared by actors |
| Reverse pass | **Counter** — defenses / reactions |
| Crystallize | **Resolve** — table-driven net effects → pure vitals actions |

v0 **does not** implement multipass combat. It only needs single-body channels (health, stamina, hunger, thirst, fatigue) and host-ordered `apply` then `tick`. This appendix freezes vocabulary so a later combat layer does not re-import physics branding or rewrite `vital_graph` into a wave equation.

### Priority order (product)

1. **Era-skills first** — content graph + deterministic `mint` (who can exist / what skills exist).  
2. **Vitals next** — body channels + passive survival sim (eat, rest, hunger, fatigue, simple `TakeDamage`).  
3. **Combat resolve later** — offer / counter / resolve when identity + vitals are solid.

Combat is **not** required for the educational historical identity substrate. Survival/vitals alone already exercise the runtime half.

### PvE vs PvP

| Mode | Fit |
|------|-----|
| **PvE-first (recommended)** | Host or content authors declare NPC **offers** and **counters** (or scripted AI tables). Same resolve function; one human player + environment. Matches closed-world content and golden tests. |
| **PvP later** | Same protocol: both sides submit offers/counters; resolve is pure and deterministic given seed + declarations. No separate engine—only input source changes (second human / lag compensation / netcode are **host** problems, not core lib). |

Design rule: implement **resolve as a pure function** with no assumption about who authored the intents. PvE is the default **content and example** focus; PvP is a hosting mode, not a fork of the math.

### Protocol (normative when implemented)

```text
1. OFFER   — each actor declares zero or more tagged intents
             (e.g. attack:fire_bolt, attack:melee_swing)
             Gated by Profile skills + ActionAllowList + equipment tags.

2. COUNTER — each actor declares zero or more defenses/reactions
             (e.g. defend:mana_shield, defend:material_brass, defend:dodge)
             Or auto-derived from equipped loadout if host chooses.

3. RESOLVE — interaction table (JSON content pack) maps
             (offer_tags × counter_tags) → list of pure vital_graph Actions
             (and optional equipment durability deltas owned by host).

4. APPLY   — host runs Action list on each BodyState via existing Model A apply.

5. TICK    — optional passive tick after the clash (DoT, burn, fatigue).
```

```mermaid
sequenceDiagram
  participant H as Host
  participant R as resolve pack
  participant V as vital_graph

  H->>H: collect offers[] + counters[]
  H->>R: resolve(offers, counters, seed?)
  R-->>H: Action[] per actor (pure numerics)
  H->>V: apply each Action
  H->>V: tick(n) optional
```

### Content, not multipass numerology

Interesting design lives in **typed tags + tables**, not graph reversal:

| Offer tags (example) | Counter tags (example) | Resolve recipe (example) |
|----------------------|------------------------|---------------------------|
| `element:fire` | `shield:mana` | Spend mana; reduce fire damage 80% → residual `TakeDamage` |
| `element:fire` | `material:wood` | Damage shield durability (host); partial HP leak |
| `element:fire` | `material:brass` | Mostly block HP; small stamina cost |
| `element:fire` | *(none)* | Full `TakeDamage { amount }` |

- **era_skills** / equipment content owns **which tags** a Profile or loadout may use.  
- **resolve pack** (future crate or `data/resolve/`) owns the **matrix**.  
- **vital_graph** only ever sees **Model A numerics** (same as food → Eat).

Magic (e.g. mana channel, mana shields) stays a **later feature pack**, consistent with v0 channel set.

### Explicit non-goals for this appendix

- No retarded/advanced/crystallized **physics** names in public APIs.  
- No requirement that counter pass “reverses” a graph.  
- No simultaneous multi-entity world graph in the first combat PR—start with **two actors**, table resolve, then expand.  
- No claim that v0 `TakeDamage` is the full combat system.

### Suggested future PR slice (after PR9 DoD)

Only when mint + vitals goldens are stable:

1. Tag vocabulary + `data/resolve/` schema.  
2. Pure `resolve(offers, counters) → Actions`.  
3. Example: scripted PvE “ember vs wooden board” → golden channel deltas.  
4. Optional mana feature flag when content needs it.

Until then, **ignore combat** in implementation priority.

---

*End of design document (Approved for implementation · v0.0.1 rev 5 — chronicle-kit; Appendix A combat post-v0).*
