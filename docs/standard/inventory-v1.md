# Inventory bag v1

Portable **item-class stacks** with provenance. Not shop UI, not bulk stockpile.

## Normative decisions

| Topic | Decision |
|-------|----------|
| Role | Portable **instance bag** (item classes), not shop UI |
| Line | **class_id + qty + provenance** |
| Owners | **Actor bag** + **community treasury bag** |
| Snapshot | **v1.1** additive `inventory` on `SnapshotActor` |
| Stacking | By **class_id only**; first provenance wins on merge |
| Transfer | **All-or-nothing** quantity |
| Craft | Recipe **outputs** deposit into actor bag (`deposit_crafted`) |
| Tax | `levy_items` person bag → `CommunityTreasury.bag` (item path separate from resource tax) |

## Distinct from Stockpile

| Stockpile (`res_*`) | InventoryBag (item classes) |
|---------------------|------------------------------|
| Bulk resources | Portable goods tokens |
| Craft **inputs** | Craft **outputs**, loot, gear |
| Era abundance / biomes | Provenance + person ownership |
| `tax res_grain 5` | `bag tax grain 5` |

Harvest yields stay in **stocks** (resources). Bags hold **item class** ids from the item pack (`iron_spear`, crafted goods, etc.).

## Line + provenance

```text
InventoryLine { item_class_id, qty, provenance }
InventoryProvenance { kind, source?, community_id?, tick? }
```

**Kinds:** `unknown` · `crafted` · `loot` · `tax` · `tribute` · `transfer` · `purchase`

On merge of the same `item_class_id`, **qty adds** and **existing provenance is kept** (first-write wins). No unique-item identity in v1.

## API (`chronicle_join::inventory`)

```text
InventoryBag::new / qty / add / try_remove / can_afford / try_remove_all
transfer_items(from, to, class, qty)          // all-or-nothing
transfer_items_all(from, to, amounts)
deposit_crafted(bag, class, qty, recipe, community, tick)
levy_items(person, treasury, amounts, community, tick)
tribute_items(from_treasury, to_treasury, amounts)
```

`CommunityTreasury.bag` is the public item store alongside `stocks` + `ledger`.

## Snapshot

`SnapshotActor.inventory` (serde default empty) — **additive** on schema v1; hosts without the field still load.

Treasury bags remain in economy state (sandbox treasuries / future snapshot **extensions** or v2 promotion), not on the actor row.

## Sandbox surface

```text
bag | bag add <item> <n> [actor:N]
bag give <to_idx> <item> <n>
bag tax <item> <n>
```

Craft success deposits outputs into the focus actor bag. Snapshot roundtrip preserves actor bags.

## Out of scope (v1)

- Unique serials / durability / enchantment  
- Shop prices / market matching  
- Equipment slots (weapon/shield/armor remain host combat fields)  
- Automatic harvest → bag (resources stay on stockpile)  
- Forgery / document quality (platform path §7)  
