# kit_sandbox — primary chronicle-kit development host

**Not a ship game.** This is the integrated host that exercises the full kit
while we finish rounding out chronicle-kit. A thin MVP *playable* host comes
**after** kit surfaces are stable and driven from here.

## Role in the stack

```text
chronicle-kit (rules)  ← finish here first
       ↑
 kit_sandbox (this)    ← maximum exercise / design feedback
       ↑
 thin MVP host (later) ← Godot/Bevy presentation only
```

| Layer | Purpose |
|-------|---------|
| `kit_sandbox` | Wire every kit API; regression full-loop test |
| `xr_combat_host` / `desktop_combat_host` | Combat feel + continuous resolve |
| Future MVP host | Art + input only; call same patterns as sandbox |

## Run

```bash
cargo run -p kit_sandbox
cargo run -p kit_sandbox -- demo
cargo run -p kit_sandbox -- coverage
cargo test -p kit_sandbox
```

## Suggested playtest loop

```text
mint demo
climate
equip bone_point
swing heavy animal:animal_deer
stock list
learn skill_gathering_edible_plants
practice skill_gathering_edible_plants
economy
era ready
probe stone_knife
passport import
atrophy
coverage
```

## Coverage rule

**New kit API →** `HostWorld` method + command + `coverage` line + test  
**before** any thin MVP host work.

See `coverage` command / `HostWorld::coverage_report()` for the live matrix.

## Commands (summary)

Identity: `mint`, `settle`, `passport`  
Community: `climate`, `community`, `density`, `era`  
Skills: `learn`, `mentor`, `practice`, `apprentice`, `advance`, `atrophy`  
Body/combat: `tick`, `eat`, `rest`, `equip`, `swing`, `block`  
World: `biome`, `ecosystem`, `animals`, `stock`, `craft`, `recipes`, `economy`  
Meta: `status`, `coverage`, `help`
