# Module boundaries v1 — composition, SoR, and non-breaking growth

**Status:** Normative for library design and host composition.  
**Audience:** Kit maintainers and host authors.  
**Companion:** [positioning.md](./positioning.md), [README.md](./README.md) (conformance table).

This document exists so we can **add modules** and **ship flagship games that use many of them** without:

- accidentally making optional surfaces **required for Core**  
- welding **climate**, **live person**, and **combat** into one indivisible stack  
- creating **dual systems of record** for the same fact  
- painting future genres (e.g. multi-realm strategy) out of a thin slice  

---

## 1. Product stance

| Claim | Meaning |
|-------|---------|
| chronicle-kit is **middleware** | Rules + canonical state **shapes**; not renderer, accounts, or netcode |
| **Flagship may enable all modules** | Full composition is a valid product goal |
| **No title must enable all modules** | Conformance is modular; hosts pick a slice |
| **One sim authority per world slice** | Many modules, one writer for live sim facts ([place-authority-v1](./place-authority-v1.md)) |

**SoR (system of record)** = who wins when two systems disagree about a fact.  
SoR is about **truth ownership**, not about keeping the product small.

---

## 2. Systems of record (locked)

| Kind of truth | SoR | Notes |
|---------------|-----|--------|
| Vocabulary (what a skill/item *is*) | **Content pack** + `content_version` | Read-only at runtime for a given pack |
| Live identity competence / residency | **Sim authority** holding `Profile` | Passport is a portable *export* of that truth |
| Body channels now | **Sim authority** holding `BodyState` | Host schedules apply/tick |
| Place topology, bags, contracts, feuds, docs… | **Sim authority** module books when enabled | Optional books are still single-writer |
| Art, dialogue, weapon feel, quest graphs | **Host** | Never kit Core |
| Personality geometry / trait duals (PDS, etc.) | **Host or sibling generator** writing optional [persona anchors](./persona-anchors-v1.md) | Kit stores anchors only; never depends on PDS |
| Login / billing / anti-cheat | **Platform** | Never kit |

### Dual-SoR anti-patterns (do not ship)

| Anti-pattern | Why it breaks |
|--------------|---------------|
| Client and server both freely rewrite `Profile` | Exploits / desync |
| Content pack and live DB both redefine skill meaning without version | Interop lies |
| UI invents standing/taxes without going through rules + books | Silent dual writer |
| Kit owns mesh ids or account identity | Wrong domain |

**Caches are fine.** Dual writers are not.

---

## 3. Ring model (composition)

Modules nest by **dependency intent**. Outer rings **may** use inner rings; inner rings **must not require** outer rings.

```text
  Host forever — art, netcode, dialogue, gacha, match UX, feel packs
        ▲
  Institutions / friction — contracts, people-conflict, §7 docs, gov/treasury/seats
        ▲
  World structure — place graph, calendar, biome economy balance
        ▲
  Goods — stocks, craft/labor readiness, inventory bags
        ▲
  Body / combat math — vital_graph; person combat hosts; place defense vs dens
        ▲
  Social soft power — standing, cohesion, multi-holding (default Off)
        ▲
  CORE — content pack, Profile, residency, climate derive, passport
```

| Ring | Required for Core interop? | Primary crates / docs |
|------|----------------------------|------------------------|
| **Core** | **Yes** | `era_skills`, climate/community; [passport-v1](./passport-v1.md), [community-climate-v1](./community-climate-v1.md), [vocabulary-v1](./vocabulary-v1.md) |
| Social | No (Off default) | [social-access-v1](./social-access-v1.md) |
| Body / combat math | No | `vital_graph`; host combat examples; ecosystem + defense optional |
| Goods | No (Recommended for economy titles) | resources/craft/labor; [inventory-v1](./inventory-v1.md) |
| World structure | No | [place-graph-v1](./place-graph-v1.md), [calendar-v1](./calendar-v1.md), [economy-balance-v1](./economy-balance-v1.md) |
| Institutions | No | [contracts-v1](./contracts-v1.md), [people-conflict-v1](./people-conflict-v1.md), [information-truth-v1](./information-truth-v1.md), governance |
| Snapshot | Recommended multiplayer | [world-snapshot-v1](./world-snapshot-v1.md) — dump of **enabled** modules only |
| Host forever | N/A | [positioning](./positioning.md), [bridges](./bridges.md) |

**Implementation note:** Code may live in one workspace crate (`chronicle_join`) for ergonomics. **Logical** modules still obey this ring table for API design and conformance claims.

---

## 4. Three primary seams (do not fuse)

These are the seams the multi-realm / “climate-heavy” genres force into clarity:

### 4.1 Place climate

- **About:** What is majority-normal *here* (tech/items floor).  
- **Needs:** place id, content pack, **sample of who counts** (residents by default).  
- **Must not require:** body tick, combat resolve, inventory bags, contract books.  
- **Sample flexibility:** Host may pass a reduced or synthetic sample (officers, abstract residents). Density sample ≠ full combat roster.

### 4.2 Live person (identity continuum)

- **About:** One portable competence identity over time (learn, practice, atrophy, career stage, residency).  
- **Needs:** content pack, Profile.  
- **Must not require:** place graph, seasons, feuds, or host combat feel.  
- **Not the same as:** a gacha roster unit or a match-instance fighter.

### 4.3 Combat energy (mostly host)

- **Person combat:** host contacts → pure body `Action`s; skill may soft-modulate only; **engagement never skill-gated**.  
- **Place defense:** settlement posture vs ecosystem pressure (optional; place-side).  
- **Must not become Core** or block climate-only hosts.

**Rule of thumb:** climate is **place + sample**; live person is **one Profile’s career**; combat is **host energy applied to optional body math**.

---

## 5. Module dependency rules (normative)

When designing or extending a module **M**:

1. **List hard dependencies** (types/functions M cannot compile or mean anything without).  
2. Hard dependencies must only point **inward** on the ring map (or sideways within the same ring with an explicit note).  
3. Prefer **host-supplied inputs** over new hard deps (e.g. climate takes `&[&Profile]`, not “must load CombatState”).  
4. **Default Off / empty** for friction modules (social, conflict books).  
5. **Serde defaults** on additive snapshot/passport fields so old dumps still load.  
6. **Do not** put host presentation types in kit public APIs.  
7. **Do not** require a module solely because the sandbox exercises it.

### Allowed soft edges (adapters, not fusion)

| Soft edge | Pattern |
|-----------|---------|
| Craft checks climate commonness | Optional `ContextState` input; craft still defined without it |
| Body eats food class | Host/join resolves class → pure `Action` (Model A) |
| Season scales seed/levy | Host multiplies factors; stocks API remains season-free |
| Contract breach → conflict incident | Host or thin helper calls both; books stay separate |
| Snapshot extensions | Only serialize modules the authority enabled |
| Occupation influence weights | World-structure balance computes map from `resource_affinity` + place biomes; Core mint accepts optional map only (no Goods/Institutions import). Governance may apply as policy; never required for mint. |

### Forbidden hard edges (paint-out risks)

| Do not require… | …in order to use |
|-----------------|------------------|
| Body tick / combat state | Climate derive or passport |
| Full place graph | Single-community climate |
| Social On | Core mint/residency (residency APIs exist either way) |
| Inventory bags | Profile competence |
| §7 archive | Climate or craft |
| Multipass combat tables | Continuous body or XR host path |

---

## 6. Content format and packs

- Content **ids + closed-world validation** are normative.  
- **File format** (JSON today) is an implementation choice, not a product lock — see design content-format decision.  
- New modules should add **pack surface** only when vocabulary is shared across hosts; ephemeral host-only tables stay host-side.

---

## 7. Snapshot and versioning discipline

| Surface | Breaking change | Additive / non-breaking |
|---------|-----------------|-------------------------|
| Passport / snapshot **schema version** | Bump when required shape changes | Optional fields with defaults |
| Content pack | Bump `content_version`; regenerate goldens if mint changes | New ids in same version only if closed-world still holds |
| Module API | Prefer new functions over changing semantics of old ones | Feature flags / empty books |
| Extensions bag | New optional keys OK | Removing/renaming keys without version = break |

**Snapshot core** remains profiles + bodies + active place + clocks (+ actor inventory).  
**Extensions** carry optional module books ([world-snapshot-v1](./world-snapshot-v1.md)). Never force extensions for Core compliance.

---

## 8. Composition recipes (non-normative examples)

### 8.1 Minimum interop host

```text
Content + Core (passport, residency, climate)
```

### 8.2 Continuous survival / craft sandbox

```text
Core + Body + Goods + Calendar ± Places ± Social
```

### 8.3 Multi-settlement / soft empire

```text
Core + Places + Social + Governance/treasury ± Contracts
```

### 8.4 Multi-realm / climate-heavy (e.g. strategy meta)

```text
Core + Places ± Social ± Treasury + Snapshot
Person combat / roster / gacha = host only
Climate sample = officers or abstract residents, not full roster bodies
```

### 8.5 Flagship “all modules”

```text
All rings enabled on one sim authority
Host still owns presentation and transport
```

Valid product goal. Not the definition of Core.

---

## 9. Checklist: adding a future module

Copy this into the PR description:

- [ ] **Name** and one-sentence responsibility  
- [ ] **Ring** placement (must not sit under Core unless interop-breaking without it)  
- [ ] **SoR** for its facts (usually sim authority book + content ids)  
- [ ] **Hard dependencies** (inward only)  
- [ ] **Default** empty/Off when unused  
- [ ] **Host forever** list (what we refuse to standardize)  
- [ ] **Snapshot:** core field vs extensions key vs out of band  
- [ ] **Conformance** row in [README.md](./README.md)  
- [ ] **Sandbox** optional command only if module is optional  
- [ ] **No new weld** of climate ↔ body ↔ combat without an explicit adapter doc  

---

## 10. Relationship to secret sauce

Secret sauce (local generative climate, arrival careers, class vocabulary, continuous body) remains product identity.  
**Modularity** means:

- climate and arrival careers can ship **without** body  
- body can ship **without** multi-realm graph  
- flagship can still turn **all** of it on  

Do not abandon the sauce; do not fuse its ingredients into one mandatory crystal.

---

## 11. Document history

| Rev | Note |
|-----|------|
| v1 | Initial normative ring map, SoR table, three seams, dependency rules, recipes, add-module checklist |
