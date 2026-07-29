# Positioning — what chronicle-kit standardizes

## Elevator

chronicle-kit is a **non-visual rules layer** for open-world and MMO-able hosts: portable **competence**, **local community climate**, and optional **generative economy** math. Hosts keep brand identity (art, dialogue, maps, netcode).

**Composition:** modules are optional rings around Core — see [module-boundaries.md](./module-boundaries.md). Flagship may enable all; no title must.

## We standardize

1. **Passport** — skills, ranks, career stage, heritage bias inputs, community memberships (resident/traveler), content_version.  
2. **Vocabulary** — stable abstract ids for skills, jobs, tech flags, item classes, resources, recipes.  
3. **Community climate** — density-gated majority floor derived from a **local** resident sample (never a global tech tree by default).  
4. **Career path** — unemployed arrival → learn → apprentice → qualified in the local economy.  
5. **Economy surface (module)** — craft eligibility, commission matching, labor health, multi-factor era readiness.  
6. **Body surface (module)** — continuous apply/tick channels without battle mode.

## We refuse to standardize (host forever)

| Domain | Why |
|--------|-----|
| Meshes, audio, VFX | Brand; use glTF/VRM/OMI for assets if desired |
| Accounts / login | Platform concern (OIDC, Steam, etc.) |
| Netcode / anti-cheat | Host authority |
| Quest graphs / dialogue | Narrative brand |
| Inventory **unique instances** / shop UI | Host slots & presentation; kit has **class stacks** + provenance ([inventory-v1](./inventory-v1.md)) |
| Combat multipass resolve | Optional; **primary host path is continuous VR/AR** (`examples/xr_combat_host`) |
| Blockchain / web3 | Host choice only |

## Relation to industry efforts

| Effort | Overlap | chronicle-kit role |
|--------|---------|-------------------|
| OMI / W3C Metaverse Interop | Identity *protocols*, inventory *objects*, social | We define **competence + climate rules**, not avatar files |
| glTF / VRM | Avatars, wearables, scenes | Presentation binding only |
| OpenXR | Runtime | Client stack only |
| Typical MMO DB schemas | Character, skills, jobs, economy | Our Passport + Economy map cleanly; we add **local density climate** |

## Interoperability claim (normative intent)

> Compatible hosts can import a Chronicle Passport and evaluate the same job eligibility, craft competence, and community majority climate given the same content_version and local sample — without sharing art or servers.

## Non-goals for “becoming the standard”

- Replacing engines (Unity, Unreal, custom)  
- Shipping an MMO service  
- Forcing one global content pack forever (reference NEO/BRZ/IRN packs are examples)  
- Competing with Khronos on 3D formats  
