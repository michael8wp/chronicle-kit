//! Chronicle Passport v1 — portable identity document for interop / lobby handoff.

use crate::error::MintError;
use crate::types::Profile;
use serde::{Deserialize, Serialize};

/// Current passport document schema version (breaking changes increment this).
pub const PASSPORT_SCHEMA_VERSION: u32 = 1;

/// Portable passport wrapping a living [`Profile`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Passport {
    /// Normative schema version for this document shape.
    pub passport_schema_version: u32,
    /// Content pack version the profile is associated with.
    pub content_version: String,
    /// Living identity sheet.
    pub profile: Profile,
}

/// Errors importing a passport.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PassportError {
    /// Unsupported or future schema version.
    #[error("unsupported passport_schema_version {got} (supported {supported})")]
    UnsupportedSchema {
        /// Document version.
        got: u32,
        /// Implementation supports this version.
        supported: u32,
    },
    /// content_version mismatch when host requires exact match.
    #[error("content_version mismatch: passport={passport}, expected={expected}")]
    ContentVersionMismatch {
        /// Passport field.
        passport: String,
        /// Host expectation.
        expected: String,
    },
    /// Serde / structural failure.
    #[error("passport parse: {0}")]
    Parse(String),
    /// Wrapped mint-style content error.
    #[error("{0}")]
    Other(String),
}

impl From<MintError> for PassportError {
    fn from(e: MintError) -> Self {
        PassportError::Other(e.to_string())
    }
}

/// Export a profile into a Passport v1 document.
///
/// Uses `profile.content_version` as the document content_version.
pub fn export_passport(profile: &Profile) -> Passport {
    Passport {
        passport_schema_version: PASSPORT_SCHEMA_VERSION,
        content_version: profile.content_version.clone(),
        profile: profile.clone(),
    }
}

/// Import a passport into a [`Profile`].
///
/// Checks `passport_schema_version`. If `expected_content_version` is `Some`,
/// requires exact match on `content_version`.
pub fn import_passport(
    passport: Passport,
    expected_content_version: Option<&str>,
) -> Result<Profile, PassportError> {
    if passport.passport_schema_version != PASSPORT_SCHEMA_VERSION {
        return Err(PassportError::UnsupportedSchema {
            got: passport.passport_schema_version,
            supported: PASSPORT_SCHEMA_VERSION,
        });
    }
    if let Some(exp) = expected_content_version {
        if passport.content_version != exp {
            return Err(PassportError::ContentVersionMismatch {
                passport: passport.content_version,
                expected: exp.to_string(),
            });
        }
    }
    Ok(passport.profile)
}

/// Serialize passport to JSON string (pretty optional via host).
pub fn passport_to_json(passport: &Passport) -> Result<String, PassportError> {
    serde_json::to_string(passport).map_err(|e| PassportError::Parse(e.to_string()))
}

/// Deserialize passport from JSON string.
pub fn passport_from_json(json: &str) -> Result<Passport, PassportError> {
    serde_json::from_str(json).map_err(|e| PassportError::Parse(e.to_string()))
}

/// Round-trip helper for conformance tests.
pub fn passport_round_trip(profile: &Profile) -> Result<Profile, PassportError> {
    let p = export_passport(profile);
    let json = passport_to_json(&p)?;
    let parsed = passport_from_json(&json)?;
    import_passport(parsed, Some(&profile.content_version))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{workspace_data_dir, ContentPack};
    use crate::mint::mint_arrival;

    #[test]
    fn arrival_passport_round_trip() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let mut p = mint_arrival(&pack, "NEO", 99).unwrap();
        p.enter_as_traveler("village_test", Some(1));
        p.become_resident("village_test", Some(2));
        let back = passport_round_trip(&p).unwrap();
        assert_eq!(back.seed, 99);
        assert!(back.is_unassigned());
        assert!(back.is_resident_of("village_test"));
        assert_eq!(
            back.active_residency_display().as_deref(),
            Some("Resident · village_test")
        );
    }

    #[test]
    fn reject_wrong_schema_version() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let p = mint_arrival(&pack, "NEO", 1).unwrap();
        let mut doc = export_passport(&p);
        doc.passport_schema_version = 99;
        let err = import_passport(doc, None).unwrap_err();
        assert!(matches!(err, PassportError::UnsupportedSchema { .. }));
    }

    #[test]
    fn reject_content_version_mismatch() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let p = mint_arrival(&pack, "NEO", 1).unwrap();
        let doc = export_passport(&p);
        let err = import_passport(doc, Some("9.9.9")).unwrap_err();
        assert!(matches!(err, PassportError::ContentVersionMismatch { .. }));
    }
}
