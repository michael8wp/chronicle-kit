//! **World calendar v1** — civil projection of `world_tick` + seasonal sim hooks.
//!
//! ## Interview locks
//!
//! - **Tick is authority** — calendar is a pure function of `world_tick` + config  
//! - Granularity: **year + season + day_of_season** (no required months/hours)  
//! - Config: **code defaults + host override** (not era-specific calendars; mixed-era
//!   multi-community worlds share one civil clock)  
//! - Role: **full seasonal sim** — crop / hunt / campaign factors, lean seasons,
//!   festival windows (not display-only)  
//! - Snapshot: keep storing `world_tick`; season always re-derived  

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Default ticks that make one civil day.
pub const DEFAULT_TICKS_PER_DAY: u64 = 10;
/// Default days per season (4 × 30 = 120-day year).
pub const DEFAULT_DAYS_PER_SEASON: u64 = 30;

/// One festival window inside a season (inclusive day indices, 0-based).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FestivalWindow {
    /// Stable id (`midwinter`, `harvest_feast`, …).
    pub id: String,
    /// First day of season (0-based).
    pub start_day: u64,
    /// Last day of season (0-based, inclusive).
    pub end_day: u64,
}

impl FestivalWindow {
    /// Whether `day_of_season` falls in this window.
    pub fn contains(&self, day_of_season: u64) -> bool {
        day_of_season >= self.start_day && day_of_season <= self.end_day
    }
}

/// Seasonal economy / campaign profile for one named season.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SeasonDef {
    /// Season id (`spring`, `summer`, `autumn`, `winter`).
    pub id: String,
    /// Crop / field abundance multiplier (seed stocks, agricultural resources).
    pub crop: f64,
    /// Hunt / wild-yield multiplier.
    pub hunt: f64,
    /// Campaign / levy-war readiness multiplier (host military season).
    pub campaign: f64,
    /// Forage / wild plant multiplier (optional host use).
    #[serde(default = "default_one")]
    pub forage: f64,
    /// Lean season: stocks stress, softer levies recommended.
    #[serde(default)]
    pub lean: bool,
    /// Festival windows within this season.
    #[serde(default)]
    pub festivals: Vec<FestivalWindow>,
}

fn default_one() -> f64 {
    1.0
}

/// Host-overridable civil calendar + season table.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CalendarConfig {
    /// Ticks per civil day (≥ 1).
    pub ticks_per_day: u64,
    /// Days per season (≥ 1). All seasons share length in v1.
    pub days_per_season: u64,
    /// Ordered season cycle (length ≥ 1).
    pub seasons: Vec<SeasonDef>,
    /// Optional epoch label (host fiction: "founding", regnal era name).
    #[serde(default)]
    pub epoch_label: Option<String>,
}

impl Default for CalendarConfig {
    fn default() -> Self {
        Self::standard()
    }
}

impl CalendarConfig {
    /// Reference four-season abstract calendar (not culture-specific).
    ///
    /// Shared world clock for mixed-era communities — hosts skin display names.
    pub fn standard() -> Self {
        Self {
            ticks_per_day: DEFAULT_TICKS_PER_DAY,
            days_per_season: DEFAULT_DAYS_PER_SEASON,
            epoch_label: None,
            seasons: vec![
                SeasonDef {
                    id: "spring".into(),
                    crop: 1.15,
                    hunt: 1.05,
                    campaign: 0.75,
                    forage: 1.1,
                    lean: false,
                    festivals: vec![FestivalWindow {
                        id: "planting".into(),
                        start_day: 0,
                        end_day: 2,
                    }],
                },
                SeasonDef {
                    id: "summer".into(),
                    crop: 1.2,
                    hunt: 0.95,
                    campaign: 1.35,
                    forage: 1.0,
                    lean: false,
                    festivals: vec![FestivalWindow {
                        id: "midsummer".into(),
                        start_day: 14,
                        end_day: 16,
                    }],
                },
                SeasonDef {
                    id: "autumn".into(),
                    crop: 1.4,
                    hunt: 1.25,
                    campaign: 0.9,
                    forage: 1.15,
                    lean: false,
                    festivals: vec![FestivalWindow {
                        id: "harvest_feast".into(),
                        start_day: 20,
                        end_day: 24,
                    }],
                },
                SeasonDef {
                    id: "winter".into(),
                    crop: 0.4,
                    hunt: 0.7,
                    campaign: 0.35,
                    forage: 0.45,
                    lean: true,
                    festivals: vec![FestivalWindow {
                        id: "midwinter".into(),
                        start_day: 14,
                        end_day: 16,
                    }],
                },
            ],
        }
    }

    /// Days in a full year.
    pub fn days_per_year(&self) -> u64 {
        let n = self.seasons.len().max(1) as u64;
        self.days_per_season.max(1).saturating_mul(n)
    }

    /// Ticks in a full year.
    pub fn ticks_per_year(&self) -> u64 {
        self.days_per_year()
            .saturating_mul(self.ticks_per_day.max(1))
    }

    /// Ticks in one season.
    pub fn ticks_per_season(&self) -> u64 {
        self.days_per_season
            .max(1)
            .saturating_mul(self.ticks_per_day.max(1))
    }

    /// Season definition by index (wraps empty → synthetic spring).
    pub fn season_at(&self, index: usize) -> SeasonDef {
        if self.seasons.is_empty() {
            return SeasonDef {
                id: "spring".into(),
                crop: 1.0,
                hunt: 1.0,
                campaign: 1.0,
                forage: 1.0,
                lean: false,
                festivals: vec![],
            };
        }
        self.seasons[index % self.seasons.len()].clone()
    }
}

/// Civil date derived from a tick.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CivilDate {
    /// Source tick.
    pub tick: u64,
    /// Year index from epoch (0-based).
    pub year: u64,
    /// Season index in the cycle (0-based).
    pub season_index: usize,
    /// Season id string.
    pub season_id: String,
    /// Day within season (0-based).
    pub day_of_season: u64,
    /// Day within year (0-based).
    pub day_of_year: u64,
    /// Absolute day count from epoch (0-based).
    pub absolute_day: u64,
}

/// Resolved seasonal factors at a tick (sim hooks).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SeasonFactors {
    /// Season id.
    pub season_id: String,
    /// Crop multiplier.
    pub crop: f64,
    /// Hunt multiplier.
    pub hunt: f64,
    /// Campaign multiplier.
    pub campaign: f64,
    /// Forage multiplier.
    pub forage: f64,
    /// Lean season flag.
    pub lean: bool,
    /// Active festival ids (if any).
    pub festivals: Vec<String>,
}

impl SeasonFactors {
    /// Neutral factors (no seasonal effect).
    pub fn neutral() -> Self {
        Self {
            season_id: "none".into(),
            crop: 1.0,
            hunt: 1.0,
            campaign: 1.0,
            forage: 1.0,
            lean: false,
            festivals: vec![],
        }
    }

    /// True when campaign season is "open" (factor ≥ 1.0).
    pub fn campaign_open(&self) -> bool {
        self.campaign >= 1.0
    }
}

/// Project `world_tick` into a civil date.
pub fn civil_date(tick: u64, cfg: &CalendarConfig) -> CivilDate {
    let tpd = cfg.ticks_per_day.max(1);
    let dps = cfg.days_per_season.max(1);
    let n_seasons = cfg.seasons.len().max(1) as u64;
    let days_per_year = dps.saturating_mul(n_seasons);

    let absolute_day = tick / tpd;
    let year = absolute_day / days_per_year;
    let day_of_year = absolute_day % days_per_year;
    let season_index = (day_of_year / dps) as usize;
    let day_of_season = day_of_year % dps;
    let season = cfg.season_at(season_index);

    CivilDate {
        tick,
        year,
        season_index: season_index % cfg.seasons.len().max(1),
        season_id: season.id,
        day_of_season,
        day_of_year,
        absolute_day,
    }
}

/// Seasonal factors (crop/hunt/campaign/lean + festivals) at `tick`.
pub fn season_factors_at(tick: u64, cfg: &CalendarConfig) -> SeasonFactors {
    let date = civil_date(tick, cfg);
    let season = cfg.season_at(date.season_index);
    let festivals: Vec<String> = season
        .festivals
        .iter()
        .filter(|f| f.contains(date.day_of_season))
        .map(|f| f.id.clone())
        .collect();
    SeasonFactors {
        season_id: season.id,
        crop: finite_pos(season.crop, 1.0),
        hunt: finite_pos(season.hunt, 1.0),
        campaign: finite_pos(season.campaign, 1.0),
        forage: finite_pos(season.forage, 1.0),
        lean: season.lean,
        festivals,
    }
}

fn finite_pos(v: f64, fallback: f64) -> f64 {
    if v.is_finite() && v >= 0.0 {
        v
    } else {
        fallback
    }
}

/// Active festival windows at `tick`.
pub fn active_festivals(tick: u64, cfg: &CalendarConfig) -> Vec<FestivalWindow> {
    let date = civil_date(tick, cfg);
    let season = cfg.season_at(date.season_index);
    season
        .festivals
        .into_iter()
        .filter(|f| f.contains(date.day_of_season))
        .collect()
}

/// Ticks remaining until the next season boundary (0 if already at boundary start).
pub fn ticks_to_next_season(tick: u64, cfg: &CalendarConfig) -> u64 {
    let tps = cfg.ticks_per_season().max(1);
    let into = tick % tps;
    if into == 0 {
        0
    } else {
        tps - into
    }
}

/// First tick of the given absolute day (0-based).
pub fn tick_at_absolute_day(absolute_day: u64, cfg: &CalendarConfig) -> u64 {
    absolute_day.saturating_mul(cfg.ticks_per_day.max(1))
}

/// Scale a continuous value by crop factor (agriculture / seed).
pub fn scale_for_crop(value: f64, factors: &SeasonFactors) -> f64 {
    if !value.is_finite() {
        return 0.0;
    }
    value * factors.crop
}

/// Scale richness by crop for biome seed / abundance hosts.
pub fn seasonal_richness(richness: f64, factors: &SeasonFactors) -> f64 {
    let r = if richness.is_finite() && richness >= 0.0 {
        richness
    } else {
        1.0
    };
    r * factors.crop
}

/// Scale integer yield by hunt factor (floor, min 0; at least 1 if input ≥ 1 and hunt > 0).
pub fn scale_qty_for_hunt(qty: u64, factors: &SeasonFactors) -> u64 {
    if qty == 0 {
        return 0;
    }
    let h = factors.hunt;
    if h <= 0.0 {
        return 0;
    }
    let scaled = (qty as f64 * h).floor() as u64;
    if scaled == 0 && h > 0.0 {
        1
    } else {
        scaled
    }
}

/// Scale a yield map by hunt factor.
pub fn scale_yields_for_hunt(
    yields: &BTreeMap<String, u64>,
    factors: &SeasonFactors,
) -> BTreeMap<String, u64> {
    yields
        .iter()
        .map(|(k, v)| (k.clone(), scale_qty_for_hunt(*v, factors)))
        .filter(|(_, v)| *v > 0)
        .collect()
}

/// Recommended levy fraction scale in lean seasons (softer public take).
///
/// Returns 0.55 when lean, else 1.0. Multiply host `DEFAULT_LEVY_FRACTION` by this.
pub fn levy_season_scale(factors: &SeasonFactors) -> f64 {
    if factors.lean {
        0.55
    } else {
        1.0
    }
}

/// Human-readable civil line for hosts / sandbox.
pub fn format_civil_date(date: &CivilDate, factors: &SeasonFactors) -> String {
    let mut s = format!(
        "Y{} {} day {} (doy {} · t={})",
        date.year,
        date.season_id,
        date.day_of_season + 1,
        date.day_of_year + 1,
        date.tick
    );
    if factors.lean {
        s.push_str(" · lean");
    }
    if factors.campaign_open() {
        s.push_str(" · campaign");
    }
    if !factors.festivals.is_empty() {
        s.push_str(" · festival:");
        s.push_str(&factors.festivals.join(","));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_zero_is_year0_spring_day0() {
        let cfg = CalendarConfig::standard();
        let d = civil_date(0, &cfg);
        assert_eq!(d.year, 0);
        assert_eq!(d.season_id, "spring");
        assert_eq!(d.day_of_season, 0);
        assert_eq!(d.day_of_year, 0);
    }

    #[test]
    fn advances_through_seasons() {
        let cfg = CalendarConfig::standard();
        let tpd = cfg.ticks_per_day;
        let dps = cfg.days_per_season;
        // First tick of summer
        let summer_tick = dps * tpd;
        let d = civil_date(summer_tick, &cfg);
        assert_eq!(d.season_id, "summer");
        assert_eq!(d.day_of_season, 0);
        // First tick of year 1
        let y1 = cfg.ticks_per_year();
        let d1 = civil_date(y1, &cfg);
        assert_eq!(d1.year, 1);
        assert_eq!(d1.season_id, "spring");
    }

    #[test]
    fn winter_is_lean_and_low_crop() {
        let cfg = CalendarConfig::standard();
        let winter_start = 3 * cfg.days_per_season * cfg.ticks_per_day;
        let f = season_factors_at(winter_start, &cfg);
        assert_eq!(f.season_id, "winter");
        assert!(f.lean);
        assert!(f.crop < 1.0);
        assert!(f.campaign < 1.0);
        assert!((levy_season_scale(&f) - 0.55).abs() < 1e-9);
    }

    #[test]
    fn midsummer_festival_active() {
        let cfg = CalendarConfig::standard();
        // summer day 15 (0-based 14)
        let t = (cfg.days_per_season + 14) * cfg.ticks_per_day;
        let f = season_factors_at(t, &cfg);
        assert_eq!(f.season_id, "summer");
        assert!(f.festivals.iter().any(|x| x == "midsummer"));
        assert!(f.campaign_open());
    }

    #[test]
    fn hunt_scale_all_or_floor() {
        let mut f = SeasonFactors::neutral();
        f.hunt = 1.25;
        assert_eq!(scale_qty_for_hunt(4, &f), 5);
        f.hunt = 0.0;
        assert_eq!(scale_qty_for_hunt(4, &f), 0);
        f.hunt = 0.1;
        assert_eq!(scale_qty_for_hunt(1, &f), 1);
    }

    #[test]
    fn seasonal_richness_multiplies_crop() {
        let f = SeasonFactors {
            season_id: "autumn".into(),
            crop: 1.4,
            hunt: 1.0,
            campaign: 1.0,
            forage: 1.0,
            lean: false,
            festivals: vec![],
        };
        assert!((seasonal_richness(2.0, &f) - 2.8).abs() < 1e-9);
    }
}
