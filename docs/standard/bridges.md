# Bridges to industry standards (non-normative)

This document is **informative**. chronicle-kit conformance does **not** require any of the following.

## glTF 2.0 (Khronos)

| Use | Relation |
|-----|----------|
| Scenes, props, LODs | Host art pipeline |
| Extensions (physics, interactivity) | Host / engine |

**Do not** embed glTF URIs in the Passport. Bind presentation via host tables:

```text
item_class "bronze_spear" → host asset key "art/weapons/spear_bronze_01"
```

## VRM / avatar formats

| Use | Relation |
|-----|----------|
| Humanoid avatars, wearables | Host character presentation |

Passport skills/ranks may **drive** which wearables unlock (host policy); the avatar file is not the passport.

## OpenXR

| Use | Relation |
|-----|----------|
| VR/AR runtime | Host client |

chronicle-kit runs server-side or offline; OpenXR is orthogonal.

## OMI / W3C Metaverse Interoperability CG

| OMI focus | chronicle-kit |
|-----------|---------------|
| Identity protocols, social graph | Host accounts + optional social |
| Inventory object transfer | Host **instances**; kit **classes + competence** |
| glTF extensions, wearables | Presentation |
| Bridging worlds | Our Passport + local climate is the **rules** bridge |

Compatible story:

```text
OMI-style world hop
  → import Chronicle Passport
  → re-bind community_id to local place
  → re-derive climate from local residents
  → host attaches VRM/glTF skin
```

## OpenID / platform accounts

Login and anti-cheat remain host/platform. Passport is **game-rules state**, not an OAuth subject.

## What not to assume

- Blockchain / NFT requirements  
- That “metaverse standard” implies shared combat or quests  
- That asset interop implies economy interop (or vice versa)  
