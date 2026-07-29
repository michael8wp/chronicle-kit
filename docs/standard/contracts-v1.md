# Contracts v1 — obligations + settlement

Not quest dialogue. Not a full legal system. Portable **who owes what by when**, with optional kit-side asset transfer on fulfill.

## Normative decisions

| Topic | Decision |
|-------|----------|
| Model | **Open → fulfilled \| breached \| cancelled** + terms |
| Parties | **Actor** (`subject_id`) or **community** (`place_id` / treasury) |
| Settlement | **On fulfill** (no escrow vault in v1) |
| Time | **`due_tick`**; `is_overdue`; host calls **breach** (no auto-crime AI) |
| Kinds | **delivery**, **debt**, **tribute** |
| Instant tax | Still separate (`levy_*` / `transfer_tribute`) — contracts are scheduled/committed |

## Distinct from

| Surface | Role |
|---------|------|
| `find_crafters` | Who *can* craft (no obligation) |
| `levy_resources` / `bag tax` | Immediate transfer |
| Standing / cohesion | Social access — host may penalize on breach |
| Calendar | Supplies ticks for `due_tick` |

## Shapes

```text
ContractParty { kind: actor|community, id }
ContractTerm =
  currency { currency_id, amount }
| resource { resource_id, amount }
| item { item_class_id, qty }

Contract {
  id, kind, state,
  obligor, obligee, terms,
  opened_tick, due_tick?,
  place_id?, recipe_id?,   // delivery/commission hint
  closed_tick?
}

ContractBook { by_id, next_id }
```

## API

```text
book.open_delivery / open_debt / open_tribute
book.fulfill(id, tick, &mut obligor_assets, &mut obligee_assets)
book.mark_fulfilled   // host already moved goods
book.breach / cancel
contract.is_overdue(tick)
book.overdue(tick) / involving(party_id)
can_afford_terms / transfer_terms
PartyAssets { stocks?, bag?, ledger? }
```

## Host duties

1. Bind parties to bags / stocks / treasuries when calling `fulfill`.  
2. Decide when to `breach` (e.g. after overdue + grace).  
3. Optional: standing penalty, seizure, or dialogue on breach.  
4. Multiplayer: keep `ContractBook` on the authority (same as place graph).

## Sandbox

```text
contract list
contract debt <amt> [due_in_ticks]          # focus → treasury currency
contract delivery <item> <n> <to|treasury> [due] [recipe]
contract tribute <res> <n> [due]
contract fulfill|breach|cancel <id>
```

Actor currency/resource terms use the sandbox **household** ledger/stocks; items use actor bags; community parties use treasuries.

## Out of scope (v1)

- Escrow / third-party vaults  
- Multi-installment amortization math  
- Courts, witnesses, seals (see §7 documents later)  
- Auto-breach on tick  
- Cross-server contracts  
