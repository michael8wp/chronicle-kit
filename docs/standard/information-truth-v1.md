# §7 Information & truth v1 — document quality, archive access, forgery

First cut of the **information / truth** platform gap. Builds on existing skill documents (scroll / tablet / book).

## Normative decisions

| Topic | Decision |
|-------|----------|
| Scope | **Document quality + archive access + forgery resolve** |
| Quality | **Writer rank + medium** → clarity grade (0..1) |
| Archive | **Institution by era** + **standing gate** when social On |
| Ops | **Deposit / consult (study) / withdraw** |
| Forgery | **Full kit resolve**: forge without source skill; inspect may Detected / Undetected |
| Not in v1 | Courts, propaganda networks, multi-hop provenance trials |

## Quality

```text
quality_from_writer(rank, medium) → 0..1
  Basic≈0.45  Intermediate≈0.70  Advanced≈0.90
  + tablet 0.05 / book 0.10
```

- Genuine inscribe sets `quality`, `is_forged=false`.  
- Study requires `quality ≥ MIN_STUDY_QUALITY` (0.25).  
- `claimed_quality` is what uncritical UI shows (`apparent_quality()`).

## Archive access

| Era | Institution | Deposit |
|-----|-------------|---------|
| NEO | None | Personal stash only |
| BRZ | StorehouseArchive | Yes |
| IRN+ | Library | Yes |

```text
can_access_archive(archive, subject_id, place_id, social, standings, min?)
  — Social Off: any institution OK
  — Social On: community standing ≥ 0.30 (default)
deposit_document / withdraw_document  — location Personal | Institutional
```

Study of an **institutional** shelf doc also requires access.

## Forgery resolve

| API | Behavior |
|-----|----------|
| `forge_skill_document` | Writer skill + materials; **no** source who knows skill; lower true quality; inflated `claimed_quality`; `is_forged` |
| `inspect_document` | Genuine / Undetected / Detected (literacy score vs concealment) |
| `study_document` | Uses **true** quality (forgeries can still teach if legible) |

Host owns presentation of “seal,” wax, and accusations. Kit answers: was it forged, and did this reader catch it?

## Distinct from

| Surface | Role |
|---------|------|
| Contracts | Obligation truth, not document glyphs |
| People-conflict | Harm incidents (forgery dispute can *feed* insult/theft later) |
| Passport | Identity competence, not library policy |

## Sandbox

```text
archive | archive deposit|withdraw <doc_id>
inscribe <skill> [medium]
forge <skill> [medium]
inspect <doc_id>
study <doc_id>
```

## API surface

```text
quality_from_writer, MIN_STUDY_QUALITY, DEFAULT_ARCHIVE_STANDING
can_access_archive, deposit_document, withdraw_document
forge_skill_document, inspect_document, ForgeryInspect
SkillDocument { quality, claimed_quality, is_forged, location, … }
```

## Out of scope (later)

- Witness seals / multi-party notarization  
- Contested authorship graphs  
- Mass propaganda / rumor sim  
- Auto-crime for depositing forgeries  
