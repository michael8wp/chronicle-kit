# Persona anchors v1 — generic bridge + NPC spawn sequence

**Status:** Normative for kit anchors; host generators (including PDS) remain optional.  
**Code:** `chronicle_join::persona`  
**Dependency rule:** **Kit never imports PDS (or any specific generator).** Generators may depend on kit.

---

## 1. Why anchors exist

Industry NPC pipelines usually stack:

1. **Role / slot** (guard, merchant) — host  
2. **Competence template** (job, skills) — kit mint  
3. **Variation** (name, noise) — host  
4. **Personality / disposition** — historically host-only, ad hoc  
5. **Live state** (body, bag, flags) — kit modules + host  

**Persona anchors** give step (4) a **stable, system-agnostic socket** on the kit side so:

- PDS (or any tabletop-style trait dual system) can develop **separately**  
- Hosts can attach industry-standard axes/tags without forking Core  
- Climate / craft / body stay free of personality geometry  

---

## 2. `PersonaAnchors` (kit type)

| Field | Type | Meaning |
|-------|------|---------|
| `system_id` | string | `none` \| `generic` \| `host` \| `pds` \| custom |
| `system_version` | string? | Generator schema version |
| `trait_tags` | string[] | Freeform tags |
| `axes` | map string → f64 | Prefer \[0,1\]; prefixed names e.g. `hexaco.openness` |
| `stress` | f64 | 0 ≈ ease / light expression; 1 ≈ strain / shadow expression |
| `payload` | JSON | **Opaque** system-specific data (PDS sectors, seeds, …) |

Kit **stores** anchors. Kit **does not** interpret `payload` or enforce PDS geometry.

Well-known axis name constants live in `persona::axis::*` (HEXACO-style prefixes as **interop hints**, not a mandatory model).

---

## 3. Dependency direction

```text
┌──────────────────────────────────────────────┐
│                 Host game                     │
│  orchestrates mint + persona + AI + art       │
└────────────┬───────────────────┬─────────────┘
             │                   │
    depends  │                   │  depends
             ▼                   ▼
     chronicle-kit          PDS / other generator
     (persona anchors)      (optional, separate)
             ▲
             │ may fill anchors
             └──── generator writes PersonaAnchors only
```

| Allowed | Forbidden |
|---------|-----------|
| PDS crate depends on `era_skills` / `chronicle_join` | `chronicle_join` depends on PDS |
| Host calls PDS then kit mint | Climate derive requires sectors |
| Snapshot carries optional persona | Passport **must** include PDS |

---

## 4. Fake structs (composition)

```rust
// Kit (real types in chronicle_join::persona)
struct PersonaAnchors { system_id, system_version?, trait_tags, axes, stress, payload }
struct NpcSpawnRequest { era_id, seed, mint, place_id?, as_resident, body_template_id,
                         skip_body, skip_persona, role?, host_tags }
enum NpcMintKind { Arrival, Background { occupation_id } }
struct NpcSpawnPlan { steps: Vec<String> }  // checklist from plan_npc_spawn()
struct HostNpc { label, role?, profile, body?, allowed_actions?, persona, bag, host_tags }

// Host-only (fake / example — not in kit)
struct HostAi { schedule, dialogue_set, combat_style }
struct HostPresentation { mesh_id, voice_id }
struct GameNpc {
    kit: HostNpc,
    ai: HostAi,
    present: HostPresentation,
}

// External generator (fake — PDS or other, not imported by kit)
trait PersonaGenerator {
    fn generate(&self, req: &NpcSpawnRequest, profile_hint: Option<&Profile>)
        -> PersonaAnchors;
}
```

---

## 5. NPC spawn sequence (one page)

Host (or example game) runs **in order**. Steps marked *optional* may no-op.

### Step 1 — Resolve role and place

```text
INPUT:  NpcSpawnRequest { role, place_id, era_id, seed, … }
OUTPUT: validated request (occupation exists if Background, place known if graph used)
```

Host decides **why** this NPC exists. Kit does not.

### Step 2 — Optional persona generate *(external)*

```text
IF NOT skip_persona:
  persona = PersonaGenerator::generate(req, profile_hint=None)
  // e.g. PDS: roll dual traits → axes + stress + payload
ELSE:
  persona = PersonaAnchors::none()
```

**May run before mint** (pure flavor) or **after mint** (bias from job). Both OK; document host choice.

### Step 3 — Kit mint profile

```text
match mint:
  Arrival    → profile = mint_arrival(pack, era_id, seed)
  Background → profile = mint_background(pack, era_id, seed, occupation_id, …)
```

Competence SoR starts here.

### Step 4 — Optional persona → kit tags *(soft bias only)*

```text
// Host/generator may push non-authoritative flavor onto profile.tags
// Must NOT invent skill ranks the pack doesn't support
profile.tags.extend(persona.trait_tags.iter().filter(host_allows_tag))
```

Kit rules (craft, climate) use **skills/jobs**, not persona axes.

### Step 5 — Optional kit body spawn

```text
IF NOT skip_body:
  Spawned { profile, body, allowed_actions } = spawn(templates, profile, SpawnConfig { … })
ELSE:
  body = None
```

### Step 6 — Optional residency

```text
IF place_id:
  if as_resident: profile.become_resident(place_id, tick)
  else:           profile.enter_as_traveler(place_id, tick)
// Climate sample later includes this profile if resident (default density rules)
```

### Step 7 — Optional bag loadout

```text
bag = InventoryBag::new()
// host: deposit class stacks from role table / loot
```

### Step 8 — Compose `HostNpc`

```text
HostNpc {
  label: host_name_gen(seed, role),
  role,
  profile,
  body,
  allowed_actions,
  persona,      // anchors from step 2 (or refreshed post-mint)
  bag,
  host_tags,
}
```

### Step 9 — Host AI / presentation

```text
GameNpc { kit: HostNpc, ai: …, present: … }
// AI may READ persona.stress / axes / payload
// Combat may use body; climate uses profile sample — still separate seams
```

### Checklist helper

```rust
let plan = plan_npc_spawn(&req);
// plan.steps lists the active steps for logging / tutorials
```

---

## 6. Data flow (ease vs stress)

| Field | Ease (stress→0) | Strain (stress→1) |
|-------|-----------------|-------------------|
| Host AI | Prefer “well” barks / cooperative plans | Prefer “poor” expression of **same** trait lines |
| `axes` | Baseline intensities | Unchanged unless generator rewrites under stress |
| `payload` | Generator-specific light mode | Generator-specific shadow mode |

Kit does not auto-flip stress. **Host or generator** sets `stress` from events (combat loss, famine, feast).

---

## 7. Snapshot / passport

| Surface | Persona |
|---------|---------|
| **Passport** | Out of scope v1 (competence only) unless host embeds custom fields outside kit |
| **SnapshotActor** | Optional `persona` field (additive, default empty) — when host wants authority dump of anchors |
| **extensions** | Alternative: `extensions.personas` map by actor key — also fine |

(Implementation may land `persona` on `SnapshotActor` when hosts need it; until then hosts may stash anchors only in live `HostNpc`.)

---

## 8. PDS bridge (external)

PDS (local design under `psychocosmic-dodecadic`) should:

1. Implement `PersonaGenerator` (or host equivalent).  
2. Fill `system_id = "pds"`, `system_version`, `axes`, `stress`, `payload` (sectors, weights, …).  
3. **Never** require kit to know sector geometry.  
4. Optionally **read** kit `Profile` / place / climate *after* mint to bias flavor (one-way).

---

## 9. Non-goals

- Kit interpreting Jung/HEXACO/PDS geometry  
- Mandatory persona for Core compliance  
- Replacing occupation mint with personality rolls  
- Clinical or scientific personality claims  

---

## 10. Document history

| Rev | Note |
|-----|------|
| v1 | Anchors type, dependency rule, nine-step NPC spawn sequence, HostNpc composition |
