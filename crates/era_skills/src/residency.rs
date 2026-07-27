//! Community membership helpers (resident / traveler).
//!
//! Hosts call these when a PC/NPC arrives, settles, or leaves. Density and
//! context derive (join crate) default to **residents only**.

use crate::types::{CommunityMembership, Profile, ResidencyStatus};

/// Filter profiles that are **residents** of `community_id`.
pub fn residents_of<'a>(community_id: &str, profiles: &[&'a Profile]) -> Vec<&'a Profile> {
    profiles
        .iter()
        .copied()
        .filter(|p| p.is_resident_of(community_id))
        .collect()
}

/// Filter profiles that are **travelers** in `community_id`.
pub fn travelers_in<'a>(community_id: &str, profiles: &[&'a Profile]) -> Vec<&'a Profile> {
    profiles
        .iter()
        .copied()
        .filter(|p| p.is_traveler_in(community_id))
        .collect()
}

/// Anyone with a membership record (resident or traveler) for `community_id`.
pub fn present_in<'a>(community_id: &str, profiles: &[&'a Profile]) -> Vec<&'a Profile> {
    profiles
        .iter()
        .copied()
        .filter(|p| p.membership(community_id).is_some())
        .collect()
}

/// Host UI rows: `(profile_index, display_line)` for optional roster widgets.
pub fn residency_display_rows(
    community_id: &str,
    profiles: &[&Profile],
) -> Vec<(usize, String)> {
    let mut rows = Vec::new();
    for (i, p) in profiles.iter().enumerate() {
        if let Some(m) = p.membership(community_id) {
            rows.push((i, m.display_line()));
        }
    }
    rows
}

/// Count residents / travelers for a community sample.
pub fn residency_counts(community_id: &str, profiles: &[&Profile]) -> (usize, usize) {
    let mut r = 0;
    let mut t = 0;
    for p in profiles {
        match p.residency_in(community_id) {
            Some(ResidencyStatus::Resident) => r += 1,
            Some(ResidencyStatus::Traveler) => t += 1,
            None => {}
        }
    }
    (r, t)
}

/// Ensure a profile is present as traveler; no-op if already resident.
pub fn ensure_present_traveler(profile: &mut Profile, community_id: &str, tick: Option<u64>) {
    if profile.is_resident_of(community_id) {
        profile.active_community_id = Some(community_id.to_string());
        return;
    }
    profile.enter_as_traveler(community_id, tick);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{workspace_data_dir, ContentPack};
    use crate::mint::mint_arrival;

    #[test]
    fn traveler_then_resident() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let mut p = mint_arrival(&pack, "NEO", 1).unwrap();
        p.enter_as_traveler("village_a", Some(10));
        assert!(p.is_traveler_in("village_a"));
        assert!(!p.is_resident_of("village_a"));
        assert_eq!(
            p.active_residency_display().as_deref(),
            Some("Traveler · village_a")
        );
        p.become_resident("village_a", Some(20));
        assert!(p.is_resident_of("village_a"));
        assert_eq!(
            p.membership("village_a").unwrap().resident_since_tick,
            Some(20)
        );
    }

    #[test]
    fn filter_residents() {
        let pack = ContentPack::load_dir(workspace_data_dir()).unwrap();
        let mut a = mint_arrival(&pack, "NEO", 1).unwrap();
        let mut b = mint_arrival(&pack, "NEO", 2).unwrap();
        a.become_resident("c1", Some(0));
        b.enter_as_traveler("c1", Some(0));
        let all = [&a, &b];
        assert_eq!(residents_of("c1", &all).len(), 1);
        assert_eq!(travelers_in("c1", &all).len(), 1);
        assert_eq!(residency_counts("c1", &all), (1, 1));
    }
}
