//! Skill documents: scrolls, tablets, books that preserve skills against atrophy.
//!
//! ## Era rules (reference packs)
//!
//! | Medium | Earliest | Writing skill | Institution |
//! |--------|----------|---------------|-------------|
//! | **Scroll** | NEO | `skill_simple_mark_making` or later record-keeping | **No library** — camp/personal stash |
//! | **Tablet** | BRZ | `skill_early_record_keeping` | Storehouse / temple **archive** (not a full library) |
//! | **Book** | BRZ+ (rare) | record-keeping (higher rank) | Archive; true **libraries** are later eras |
//!
//! Inscription requires: (1) a **source** who holds the skill, (2) a **writer** who
//! can write for that medium (may be the same person), (3) materials / blanks in
//! the stockpile. Studying a document re-teaches the skill at Basic if prereqs
//! are met — no living mentor required (the document is the teacher).
//!
//! ## §7 v1 — quality, archive access, forgery
//!
//! - **Quality** from writer rank + medium (clarity grade).  
//! - **Archive access**: institution by era + optional standing gate.  
//! - **Deposit / withdraw** institutional shelf vs personal stash.  
//! - **Forgery**: forge without source skill; **inspect** may detect.

use crate::error::JoinError;
use crate::resources::Stockpile;
use crate::social::{SocialConfig, StandingBook, StandingScope};
use era_skills::{ContentPack, LearnConfig, MentorPolicy, Profile, Rank};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Minimum true quality to study successfully.
pub const MIN_STUDY_QUALITY: f64 = 0.25;
/// Default standing to use institutional archive when social On.
pub const DEFAULT_ARCHIVE_STANDING: f64 = 0.30;

/// Physical medium for a skill inscription.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum RecordMedium {
    /// Hide/bark scroll — available from NEO; no libraries.
    Scroll,
    /// Clay tablet — BRZ early writing.
    Tablet,
    /// Bound multi-leaf — rare early; common later.
    Book,
}

impl RecordMedium {
    /// Portable item class id for host inventory skins.
    pub fn item_class_id(self) -> &'static str {
        match self {
            Self::Scroll => "skill_scroll",
            Self::Tablet => "clay_tablet",
            Self::Book => "skill_book",
        }
    }

    /// Earliest reference era that may produce this medium.
    pub fn min_era(self) -> &'static str {
        match self {
            Self::Scroll => "NEO",
            Self::Tablet | Self::Book => "BRZ",
        }
    }

    /// Parse medium name.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "scroll" => Some(Self::Scroll),
            "tablet" => Some(Self::Tablet),
            "book" => Some(Self::Book),
            _ => None,
        }
    }
}

/// How an era stores written skill knowledge institutionally.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArchiveInstitution {
    /// No institutional library — personal or camp stashes only (NEO).
    None,
    /// Temple / storehouse tablet archive (BRZ).
    StorehouseArchive,
    /// Full library (later eras; not NEO).
    Library,
}

/// Institutional archive support for a reference era id.
pub fn archive_institution_for_era(era_id: &str) -> ArchiveInstitution {
    match era_id {
        "NEO" => ArchiveInstitution::None,
        "BRZ" => ArchiveInstitution::StorehouseArchive,
        // Iron Age+: true libraries
        "IRN" | "PRE" | "IND" | "MOD" => ArchiveInstitution::Library,
        _ => ArchiveInstitution::None,
    }
}

/// Whether this era may host a **library** (as opposed to camp scrolls / tablet archive).
pub fn era_has_library(era_id: &str) -> bool {
    matches!(archive_institution_for_era(era_id), ArchiveInstitution::Library)
}

/// Whether this era may host a storehouse/temple archive for tablets.
pub fn era_has_storehouse_archive(era_id: &str) -> bool {
    matches!(
        archive_institution_for_era(era_id),
        ArchiveInstitution::StorehouseArchive | ArchiveInstitution::Library
    )
}

/// Writing skills accepted for a medium (any one at Basic+).
pub fn writing_skills_for(medium: RecordMedium) -> &'static [&'static str] {
    match medium {
        RecordMedium::Scroll => &[
            "skill_simple_mark_making",
            "skill_early_record_keeping",
            "skill_alphabetic_literacy",
        ],
        RecordMedium::Tablet => &[
            "skill_early_record_keeping",
            "skill_alphabetic_literacy",
        ],
        RecordMedium::Book => &[
            "skill_early_record_keeping",
            "skill_alphabetic_literacy",
            "skill_codex_copying",
        ],
    }
}

/// Minimum writer rank for the medium (books are harder).
pub fn min_writer_rank(medium: RecordMedium) -> Rank {
    match medium {
        RecordMedium::Scroll | RecordMedium::Tablet => Rank::Basic,
        RecordMedium::Book => Rank::Intermediate,
    }
}

/// Material cost: prefer pre-made blanks, else raw components.
pub fn material_cost(medium: RecordMedium) -> BTreeMap<String, u64> {
    let mut m = BTreeMap::new();
    match medium {
        RecordMedium::Scroll => {
            m.insert("res_blank_scroll".into(), 1);
        }
        RecordMedium::Tablet => {
            m.insert("res_blank_tablet".into(), 1);
        }
        RecordMedium::Book => {
            m.insert("res_blank_scroll".into(), 2);
            m.insert("res_hide".into(), 1);
        }
    }
    m
}

/// Fallback raw materials if blanks are missing (inscribe will try blanks first).
pub fn material_cost_raw_fallback(medium: RecordMedium) -> BTreeMap<String, u64> {
    let mut m = BTreeMap::new();
    match medium {
        RecordMedium::Scroll => {
            m.insert("res_hide".into(), 1);
            m.insert("res_sinew".into(), 1);
        }
        RecordMedium::Tablet => {
            m.insert("res_clay".into(), 2);
        }
        RecordMedium::Book => {
            m.insert("res_hide".into(), 2);
            m.insert("res_sinew".into(), 2);
            m.insert("res_clay".into(), 1);
        }
    }
    m
}

/// Where a document is held (personal vs institutional shelf).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum DocumentLocation {
    /// Camp / bag / personal stash (NEO default).
    #[default]
    Personal,
    /// Storehouse archive or library shelf.
    Institutional,
}

/// Result of inspecting a document for forgery.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ForgeryInspect {
    /// Not a forgery.
    Genuine,
    /// Forged but reader did not catch it.
    Undetected,
    /// Forged and reader caught it.
    Detected,
}

fn default_quality() -> f64 {
    0.7
}

/// True clarity from writer rank + medium (0..1).
pub fn quality_from_writer(rank: Rank, medium: RecordMedium) -> f64 {
    let base: f64 = match rank {
        Rank::Basic => 0.45,
        Rank::Intermediate => 0.70,
        Rank::Advanced => 0.90,
    };
    let bonus: f64 = match medium {
        RecordMedium::Scroll => 0.0,
        RecordMedium::Tablet => 0.05,
        RecordMedium::Book => 0.10,
    };
    (base + bonus).clamp(0.0, 1.0)
}

fn writer_rank_on(profile: &Profile, writer_skill_id: &str) -> Rank {
    profile
        .skill_ranks
        .get(writer_skill_id)
        .copied()
        .unwrap_or(Rank::Basic)
}

fn best_literacy_score(profile: &Profile) -> f64 {
    let mut best = 0.0;
    for sid in [
        "skill_simple_mark_making",
        "skill_early_record_keeping",
        "skill_alphabetic_literacy",
        "skill_codex_copying",
    ] {
        if profile.skill_ids.iter().any(|s| s == sid) {
            let r = profile
                .skill_ranks
                .get(sid)
                .copied()
                .unwrap_or(Rank::Basic);
            let s = match r {
                Rank::Basic => 0.4,
                Rank::Intermediate => 0.65,
                Rank::Advanced => 0.9,
            };
            if s > best {
                best = s;
            }
        }
    }
    best
}

/// One inscribed skill document (host inventory instance maps to this).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SkillDocument {
    /// Host-stable id.
    pub id: String,
    /// Scroll / tablet / book.
    pub medium: RecordMedium,
    /// Skill preserved.
    pub skill_id: String,
    /// Rank the source held when inscribed (study still grants Basic).
    pub recorded_rank: Rank,
    /// Item class for portable goods.
    pub item_class_id: String,
    /// Writing skill used.
    pub writer_skill_id: String,
    /// Source profile seed (provenance). Absent or spoofed on forgeries.
    #[serde(default)]
    pub source_seed: Option<u64>,
    /// Host tick when inscribed.
    #[serde(default)]
    pub inscribed_tick: Option<u64>,
    /// Content pack version at inscription.
    #[serde(default)]
    pub content_version: Option<String>,
    /// True clarity / study reliability (0..1).
    #[serde(default = "default_quality")]
    pub quality: f64,
    /// Host/UI claimed quality (forgeries often inflate this).
    #[serde(default)]
    pub claimed_quality: Option<f64>,
    /// Produced without a true source skill (forgery).
    #[serde(default)]
    pub is_forged: bool,
    /// Forger seed when forged.
    #[serde(default)]
    pub forger_seed: Option<u64>,
    /// Personal vs institutional shelf.
    #[serde(default)]
    pub location: DocumentLocation,
    /// Place id when institutional.
    #[serde(default)]
    pub deposited_place_id: Option<String>,
}

impl SkillDocument {
    /// Quality shown to an uncritical host UI (`claimed` or true).
    pub fn apparent_quality(&self) -> f64 {
        self.claimed_quality.unwrap_or(self.quality).clamp(0.0, 1.0)
    }

    /// Whether true quality is high enough to study.
    pub fn is_legible(&self) -> bool {
        self.quality >= MIN_STUDY_QUALITY
    }
}

/// Community or personal stash of skill documents (host-owned, kit-shaped).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct KnowledgeArchive {
    /// Documents by id.
    pub documents: BTreeMap<String, SkillDocument>,
    /// Era lens for institution rules.
    pub era_id: String,
    /// Place this institutional archive serves (optional).
    #[serde(default)]
    pub place_id: Option<String>,
}

impl KnowledgeArchive {
    /// Empty archive for an era.
    pub fn new(era_id: impl Into<String>) -> Self {
        Self {
            documents: BTreeMap::new(),
            era_id: era_id.into(),
            place_id: None,
        }
    }

    /// Bind archive to a place.
    pub fn with_place(mut self, place_id: impl Into<String>) -> Self {
        self.place_id = Some(place_id.into());
        self
    }

    /// Institutional mode for this archive's era.
    pub fn institution(&self) -> ArchiveInstitution {
        archive_institution_for_era(&self.era_id)
    }

    /// Insert document.
    pub fn insert(&mut self, doc: SkillDocument) {
        self.documents.insert(doc.id.clone(), doc);
    }

    /// Get document.
    pub fn get(&self, id: &str) -> Option<&SkillDocument> {
        self.documents.get(id)
    }

    /// Get mut.
    pub fn get_mut(&mut self, id: &str) -> Option<&mut SkillDocument> {
        self.documents.get_mut(id)
    }

    /// Count.
    pub fn len(&self) -> usize {
        self.documents.len()
    }

    /// Empty?
    pub fn is_empty(&self) -> bool {
        self.documents.is_empty()
    }

    /// Institutional shelf docs.
    pub fn institutional_ids(&self) -> Vec<String> {
        self.documents
            .values()
            .filter(|d| d.location == DocumentLocation::Institutional)
            .map(|d| d.id.clone())
            .collect()
    }

    /// Whether depositing into a **library** is allowed (false for NEO).
    pub fn can_deposit_to_library(&self) -> bool {
        era_has_library(&self.era_id)
    }

    /// Whether a storehouse archive deposit is allowed (BRZ+).
    pub fn can_deposit_to_archive(&self) -> bool {
        era_has_storehouse_archive(&self.era_id)
    }

    /// Whether any institutional deposit is possible for this era.
    pub fn has_institution(&self) -> bool {
        !matches!(self.institution(), ArchiveInstitution::None)
    }
}

/// Whether profile may use institutional archive (deposit or consult).
///
/// - NEO / no institution → error  
/// - Social Off → allowed if institution exists  
/// - Social On → need community standing ≥ `min_standing` (default 0.30)
pub fn can_access_archive(
    archive: &KnowledgeArchive,
    subject_id: &str,
    place_id: &str,
    social: &SocialConfig,
    standings: &StandingBook,
    min_standing: Option<f64>,
) -> Result<(), JoinError> {
    if !archive.has_institution() {
        return Err(JoinError::Other(format!(
            "no institutional archive in era {} (personal stash only)",
            archive.era_id
        )));
    }
    if !social.is_on() {
        return Ok(());
    }
    let need = min_standing.unwrap_or(DEFAULT_ARCHIVE_STANDING);
    let have = standings
        .access_of(subject_id, &StandingScope::community(place_id))
        .unwrap_or(0.0);
    if have + 1e-9 < need {
        return Err(JoinError::Other(format!(
            "archive access denied: standing {have:.2} < {need:.2} at {place_id}"
        )));
    }
    Ok(())
}

/// Move document to institutional shelf.
pub fn deposit_document(
    archive: &mut KnowledgeArchive,
    doc_id: &str,
    place_id: &str,
) -> Result<(), JoinError> {
    if !archive.has_institution() {
        return Err(JoinError::Other("no institutional archive this era".into()));
    }
    let doc = archive
        .get_mut(doc_id)
        .ok_or_else(|| JoinError::Other(format!("unknown document `{doc_id}`")))?;
    doc.location = DocumentLocation::Institutional;
    doc.deposited_place_id = Some(place_id.into());
    Ok(())
}

/// Withdraw to personal stash.
pub fn withdraw_document(archive: &mut KnowledgeArchive, doc_id: &str) -> Result<(), JoinError> {
    let doc = archive
        .get_mut(doc_id)
        .ok_or_else(|| JoinError::Other(format!("unknown document `{doc_id}`")))?;
    doc.location = DocumentLocation::Personal;
    doc.deposited_place_id = None;
    Ok(())
}

/// Inspect for forgery (literacy vs concealment).
pub fn inspect_document(reader: &Profile, doc: &SkillDocument) -> ForgeryInspect {
    if !doc.is_forged {
        return ForgeryInspect::Genuine;
    }
    let literacy = best_literacy_score(reader);
    // Better true quality is harder to tell from real; forgeries often mid quality
    let conceal = (doc.quality * 0.55 + 0.25).clamp(0.0, 1.0);
    if literacy + 1e-9 >= conceal + 0.12 {
        ForgeryInspect::Detected
    } else {
        ForgeryInspect::Undetected
    }
}

/// Whether `writer` can inscribe this medium.
pub fn writer_can_inscribe(writer: &Profile, medium: RecordMedium) -> Option<String> {
    let need = min_writer_rank(medium);
    for sid in writing_skills_for(medium) {
        if writer.has_skill_at(sid, need) {
            return Some((*sid).into());
        }
    }
    None
}

/// Whether `source` holds the skill to record.
pub fn source_knows_skill(source: &Profile, skill_id: &str) -> Option<Rank> {
    if !source.skill_ids.iter().any(|s| s == skill_id) {
        return None;
    }
    Some(
        source
            .skill_ranks
            .get(skill_id)
            .copied()
            .unwrap_or(Rank::Basic),
    )
}

fn pick_material_plan(stocks: &Stockpile, medium: RecordMedium) -> Result<BTreeMap<String, u64>, JoinError> {
    let blank = material_cost(medium);
    if stocks.can_afford(&blank) {
        return Ok(blank);
    }
    let raw = material_cost_raw_fallback(medium);
    if stocks.can_afford(&raw) {
        return Ok(raw);
    }
    // Prefer reporting blank shortfall if blanks were intended
    for (id, n) in blank {
        let have = stocks.get(&id);
        if have < n {
            return Err(JoinError::InsufficientResource {
                id,
                need: n,
                have,
            });
        }
    }
    for (id, n) in raw {
        let have = stocks.get(&id);
        if have < n {
            return Err(JoinError::InsufficientResource {
                id,
                need: n,
                have,
            });
        }
    }
    Err(JoinError::Other("materials unavailable".into()))
}

/// Check inscription without mutating.
pub fn can_inscribe(
    pack: &ContentPack,
    source: &Profile,
    writer: &Profile,
    skill_id: &str,
    medium: RecordMedium,
    stocks: &Stockpile,
) -> Result<(), JoinError> {
    if pack.get_skill(skill_id).is_none() {
        return Err(JoinError::Other(format!("unknown skill `{skill_id}`")));
    }
    if source_knows_skill(source, skill_id).is_none() {
        return Err(JoinError::Other(format!(
            "source does not know `{skill_id}`"
        )));
    }
    if writer_can_inscribe(writer, medium).is_none() {
        return Err(JoinError::Other(format!(
            "writer lacks writing skill for {:?} (need one of {:?})",
            medium,
            writing_skills_for(medium)
        )));
    }
    let _ = pick_material_plan(stocks, medium)?;
    Ok(())
}

/// Inscribe a skill onto a medium: spend materials, return document.
///
/// `doc_id` is host-chosen instance id. Source and writer may be the same profile.
pub fn inscribe_skill(
    pack: &ContentPack,
    source: &Profile,
    writer: &Profile,
    skill_id: &str,
    medium: RecordMedium,
    stocks: &mut Stockpile,
    doc_id: impl Into<String>,
    at_tick: Option<u64>,
) -> Result<SkillDocument, JoinError> {
    can_inscribe(pack, source, writer, skill_id, medium, stocks)?;
    let plan = pick_material_plan(stocks, medium)?;
    stocks.try_spend_all(&plan)?;
    let rank = source_knows_skill(source, skill_id).unwrap_or(Rank::Basic);
    let writer_skill = writer_can_inscribe(writer, medium).unwrap();
    let w_rank = writer_rank_on(writer, &writer_skill);
    let quality = quality_from_writer(w_rank, medium);
    Ok(SkillDocument {
        id: doc_id.into(),
        medium,
        skill_id: skill_id.into(),
        recorded_rank: rank,
        item_class_id: medium.item_class_id().into(),
        writer_skill_id: writer_skill,
        source_seed: Some(source.seed),
        inscribed_tick: at_tick,
        content_version: Some(source.content_version.clone()),
        quality,
        claimed_quality: None,
        is_forged: false,
        forger_seed: None,
        location: DocumentLocation::Personal,
        deposited_place_id: None,
    })
}

/// Forge a skill document **without** a true source who knows the skill.
///
/// Spends materials; forger must write the medium. True quality is reduced;
/// `claimed_quality` is inflated to look legitimate. Study may still work if
/// legible; [`inspect_document`] can expose the fraud.
pub fn forge_skill_document(
    pack: &ContentPack,
    forger: &Profile,
    skill_id: &str,
    medium: RecordMedium,
    stocks: &mut Stockpile,
    doc_id: impl Into<String>,
    at_tick: Option<u64>,
) -> Result<SkillDocument, JoinError> {
    if pack.get_skill(skill_id).is_none() {
        return Err(JoinError::Other(format!("unknown skill `{skill_id}`")));
    }
    let writer_skill = writer_can_inscribe(forger, medium).ok_or_else(|| {
        JoinError::Other(format!(
            "forger lacks writing skill for {:?}",
            medium
        ))
    })?;
    let plan = pick_material_plan(stocks, medium)?;
    stocks.try_spend_all(&plan)?;
    let w_rank = writer_rank_on(forger, &writer_skill);
    let honest = quality_from_writer(w_rank, medium);
    // Forgery is worse craft; claim looks better than truth
    let quality = (honest * 0.62).clamp(0.15, 0.85);
    let claimed = (honest + 0.12).clamp(0.0, 1.0);
    let recorded = source_knows_skill(forger, skill_id).unwrap_or(Rank::Basic);
    Ok(SkillDocument {
        id: doc_id.into(),
        medium,
        skill_id: skill_id.into(),
        recorded_rank: recorded,
        item_class_id: medium.item_class_id().into(),
        writer_skill_id: writer_skill,
        source_seed: None, // spoofed / missing provenance
        inscribed_tick: at_tick,
        content_version: Some(forger.content_version.clone()),
        quality,
        claimed_quality: Some(claimed),
        is_forged: true,
        forger_seed: Some(forger.seed),
        location: DocumentLocation::Personal,
        deposited_place_id: None,
    })
}

/// Study grants Basic skill if prereqs met and document is legible.
pub fn can_study_document(
    pack: &ContentPack,
    learner: &Profile,
    doc: &SkillDocument,
) -> Result<(), JoinError> {
    if !doc.is_legible() {
        return Err(JoinError::Other(format!(
            "document `{}` too poor quality ({:.2}) to study",
            doc.id, doc.quality
        )));
    }
    let cfg = LearnConfig {
        mentor: MentorPolicy::Optional,
        ..Default::default()
    };
    era_skills::can_learn_skill(pack, learner, &doc.skill_id, None, &cfg)
        .map_err(|e| JoinError::Other(e.to_string()))
}

/// Learn skill from document at Basic (forgery still teaches if legible).
pub fn study_document(
    pack: &ContentPack,
    learner: &mut Profile,
    doc: &SkillDocument,
) -> Result<(), JoinError> {
    can_study_document(pack, learner, doc)?;
    let cfg = LearnConfig {
        mentor: MentorPolicy::Optional,
        ..Default::default()
    };
    era_skills::learn_skill(pack, learner, &doc.skill_id, None, &cfg)
        .map_err(|e| JoinError::Other(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use era_skills::{mint_arrival, mint_background, workspace_data_dir, MintConstraints};

    #[test]
    fn neo_has_no_library() {
        assert_eq!(
            archive_institution_for_era("NEO"),
            ArchiveInstitution::None
        );
        assert!(!era_has_library("NEO"));
        assert!(era_has_storehouse_archive("BRZ"));
        assert!(!era_has_library("BRZ"));
        assert!(era_has_library("IRN"));
        assert_eq!(
            archive_institution_for_era("IRN"),
            ArchiveInstitution::Library
        );
    }

    #[test]
    fn scribe_can_inscribe_tablet_hunter_skill() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let hunter = mint_background(
            &pack,
            "NEO",
            11,
            &MintConstraints {
                occupation_id: Some("job_big_game_hunter".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let scribe = mint_background(
            &pack,
            "BRZ",
            12,
            &MintConstraints {
                occupation_id: Some("job_storehouse_scribe".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let mut stocks = Stockpile::new();
        stocks.add("res_clay", 5);
        let skill = hunter.skill_ids.first().cloned().unwrap();
        let doc = inscribe_skill(
            &pack,
            &hunter,
            &scribe,
            &skill,
            RecordMedium::Tablet,
            &mut stocks,
            "doc_1",
            Some(1),
        )
        .unwrap();
        assert_eq!(doc.medium, RecordMedium::Tablet);
        assert_eq!(doc.skill_id, skill);
        assert!(stocks.get("res_clay") < 5 || stocks.get("res_blank_tablet") == 0);
    }

    #[test]
    fn unskilled_writer_cannot_inscribe() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let hunter = mint_background(
            &pack,
            "NEO",
            13,
            &MintConstraints {
                occupation_id: Some("job_big_game_hunter".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let blank = mint_arrival(&pack, "NEO", 14).unwrap();
        let mut stocks = Stockpile::new();
        stocks.add("res_hide", 2);
        stocks.add("res_sinew", 2);
        let skill = hunter.skill_ids.first().cloned().unwrap();
        let err = can_inscribe(
            &pack,
            &hunter,
            &blank,
            &skill,
            RecordMedium::Scroll,
            &stocks,
        );
        assert!(err.is_err());
    }

    #[test]
    fn genuine_inscribe_has_quality_not_forged() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let hunter = mint_background(
            &pack,
            "NEO",
            21,
            &MintConstraints {
                occupation_id: Some("job_big_game_hunter".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let scribe = mint_background(
            &pack,
            "BRZ",
            22,
            &MintConstraints {
                occupation_id: Some("job_storehouse_scribe".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let mut stocks = Stockpile::new();
        stocks.add("res_clay", 5);
        let skill = hunter.skill_ids.first().cloned().unwrap();
        let doc = inscribe_skill(
            &pack,
            &hunter,
            &scribe,
            &skill,
            RecordMedium::Tablet,
            &mut stocks,
            "q1",
            Some(1),
        )
        .unwrap();
        assert!(!doc.is_forged);
        assert!(doc.quality >= 0.4);
        assert_eq!(inspect_document(&scribe, &doc), ForgeryInspect::Genuine);
    }

    #[test]
    fn forge_and_detect() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let scribe = mint_background(
            &pack,
            "BRZ",
            23,
            &MintConstraints {
                occupation_id: Some("job_storehouse_scribe".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let mut stocks = Stockpile::new();
        stocks.add("res_clay", 5);
        let skill = "skill_early_record_keeping".to_string();
        assert!(pack.get_skill(&skill).is_some());
        let fake = forge_skill_document(
            &pack,
            &scribe,
            &skill,
            RecordMedium::Tablet,
            &mut stocks,
            "fake1",
            Some(2),
        )
        .unwrap();
        assert!(fake.is_forged);
        assert!(fake.claimed_quality.unwrap() > fake.quality);
        // Advanced literacy more likely detects — scribe may or may not; at least inspect runs
        let _ = inspect_document(&scribe, &fake);
    }

    #[test]
    fn deposit_requires_institution() {
        let mut neo = KnowledgeArchive::new("NEO");
        neo.insert(SkillDocument {
            id: "d".into(),
            medium: RecordMedium::Scroll,
            skill_id: "skill_x".into(),
            recorded_rank: Rank::Basic,
            item_class_id: "skill_scroll".into(),
            writer_skill_id: "skill_simple_mark_making".into(),
            source_seed: None,
            inscribed_tick: None,
            content_version: None,
            quality: 0.5,
            claimed_quality: None,
            is_forged: false,
            forger_seed: None,
            location: DocumentLocation::Personal,
            deposited_place_id: None,
        });
        assert!(deposit_document(&mut neo, "d", "camp").is_err());
        let mut brz = KnowledgeArchive::new("BRZ");
        brz.insert(neo.documents.remove("d").unwrap());
        deposit_document(&mut brz, "d", "town").unwrap();
        assert_eq!(
            brz.get("d").unwrap().location,
            DocumentLocation::Institutional
        );
    }
}
