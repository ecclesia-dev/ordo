// rubrics.rs — 1962 Roman Rite precedence rules
//
// The 1960 Codex Rubricarum (effective 1961, applied in the 1962 Missal) defines:
//   - Feast classes I–IV
//   - Temporal cycle precedence over sanctoral in privileged seasons
//   - Commemoration rules
//
// Key rules implemented:
//   1. Class I feasts always take precedence.
//   2. Class II feasts displace Class III and IV; Class III is commemorated.
//   3. Class III feasts displace Class IV; Class IV is not commemorated.
//   4. On I class Sundays, sanctoral feasts cannot displace the Sunday;
//      Class I/II sanctoral feasts are transferred; Class III/IV are simply omitted.
//   5. On II class Sundays, only a Class I sanctoral feast can displace it;
//      Class II is commemorated; III/IV are transferred or omitted.
//   6. Privileged ferias (Ash Wednesday, Holy Week, Easter octave, Pentecost octave)
//      are treated as Class I and cannot be displaced.
//   7. In 1962, only two octaves remain privileged: Easter and Pentecost (Class I).
//      All other octaves were abolished by the 1955 reforms.

use chrono::NaiveDate;
use crate::calendar::{Class, LiturgicalColor, TemporalFeast};
use crate::sanctoral::SanctoralFeast;

/// Result of applying precedence rules for a day
#[derive(Debug, Clone)]
pub struct DayResolution {
    /// Principal celebration of the day
    pub principal: CelebrationInfo,
    /// Commemorations (lower-ranked feasts mentioned but not celebrated)
    pub commemorations: Vec<CelebrationInfo>,
    /// Whether a sanctoral feast was transferred (not shown, but noted)
    pub transferred_note: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CelebrationInfo {
    pub name: String,
    pub class: Class,
    pub color: LiturgicalColor,
    pub source: CelebrationSource,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CelebrationSource {
    Temporal,
    Sanctoral,
}

impl CelebrationSource {
    #[allow(dead_code)]
    pub fn label(&self) -> &'static str {
        match self {
            CelebrationSource::Temporal  => "Temporal",
            CelebrationSource::Sanctoral => "Sanctoral",
        }
    }
}

/// Apply 1962 precedence rules to determine what is celebrated on a given day.
pub fn resolve_day(
    _date: NaiveDate,   // Reserved for transferred feast tracking in future versions
    temporal: &TemporalFeast,
    sanctoral: Option<&SanctoralFeast>,
) -> DayResolution {

    let temporal_info = CelebrationInfo {
        name: temporal.name.clone(),
        class: temporal.class.clone(),
        color: temporal.color.clone(),
        source: CelebrationSource::Temporal,
    };

    let sanctoral_info = sanctoral.map(|s| CelebrationInfo {
        name: s.name.clone(),
        class: s.class.clone(),
        color: s.color.clone(),
        source: CelebrationSource::Sanctoral,
    });

    // ── RULE 1: Privileged ferias — absolutely cannot be displaced ────────────
    // Ash Wednesday, Holy Week, Easter octave, Pentecost octave
    if temporal.is_privileged_feria && temporal.class == Class::I {
        let mut comms = Vec::new();
        // Class I or II sanctoral feast gets a commemoration (not transfer — no transfer in these seasons)
        if let Some(s) = &sanctoral_info {
            if s.class == Class::I || s.class == Class::II {
                comms.push(s.clone());
            }
        }
        return DayResolution {
            principal: temporal_info,
            commemorations: comms,
            transferred_note: None,
        };
    }

    // ── RULE 2: Class I Sundays — cannot be displaced ─────────────────────────
    if temporal.is_sunday && temporal.class == Class::I {
        let mut comms = Vec::new();
        let note = if let Some(s) = &sanctoral_info {
            match s.class {
                Class::I => {
                    // A Class I sanctoral feast on a Class I Sunday: the sanctoral feast
                    // is transferred to the next free day. Sunday wins.
                    Some(format!("{} is transferred to the next free day", s.name))
                }
                Class::II => {
                    // Commemorated
                    comms.push(s.clone());
                    None
                }
                _ => None, // III and IV are simply omitted
            }
        } else {
            None
        };
        return DayResolution {
            principal: temporal_info,
            commemorations: comms,
            transferred_note: note,
        };
    }

    // ── RULE 3: Class II Sundays ───────────────────────────────────────────────
    if temporal.is_sunday && temporal.class == Class::II {
        let mut comms = Vec::new();
        let note = if let Some(s) = &sanctoral_info {
            match s.class {
                Class::I => {
                    // Class I sanctoral displaces Class II Sunday!
                    // Sunday is commemorated
                    comms.push(temporal_info.clone());
                    return DayResolution {
                        principal: s.clone(),
                        commemorations: comms,
                        transferred_note: None,
                    };
                }
                Class::II => {
                    // Commemorated
                    comms.push(s.clone());
                    None
                }
                _ => None, // III/IV omitted (transferred)
            }
        } else {
            None
        };
        return DayResolution {
            principal: temporal_info,
            commemorations: comms,
            transferred_note: note,
        };
    }

    // ── RULE 4: Class III Sundays (After Epiphany / After Pentecost) ──────────
    if temporal.is_sunday && temporal.class == Class::III {
        if let Some(s) = &sanctoral_info {
            match s.class {
                Class::I | Class::II => {
                    // Sanctoral displaces Sunday; Sunday is commemorated
                    let comms = vec![temporal_info.clone()];
                    return DayResolution {
                        principal: s.clone(),
                        commemorations: comms,
                        transferred_note: None,
                    };
                }
                Class::III => {
                    // Temporal Sunday wins by precedence (Temporal > Sanctoral at same class)
                    // Sanctoral is commemorated
                    let comms = vec![s.clone()];
                    return DayResolution {
                        principal: temporal_info,
                        commemorations: comms,
                        transferred_note: None,
                    };
                }
                Class::IV | Class::Feria => {
                    // Class IV and Ferias are omitted
                    return DayResolution {
                        principal: temporal_info,
                        commemorations: vec![],
                        transferred_note: None,
                    };
                }
            }
        }
        return DayResolution {
            principal: temporal_info,
            commemorations: vec![],
            transferred_note: None,
        };
    }

    // ── RULE 5: Ferias (non-Sunday temporal days) ─────────────────────────────
    // For ferias, the sanctoral feast generally takes precedence if it is
    // equal or higher class, with the feria commemorated if III class or higher.

    if let Some(s) = &sanctoral_info {
        let t_class = temporal.class.clone() as i32;
        let s_class = s.class.clone() as i32;

        if s_class >= t_class {
            // Sanctoral feast wins
            let mut comms = Vec::new();
            // Feria is commemorated if it is Class I or II (privileged feria)
            // Or Class III (Advent and Lenten ferias are III)
            if t_class >= Class::III as i32 || temporal.is_privileged_feria {
                comms.push(temporal_info.clone());
            }
            return DayResolution {
                principal: s.clone(),
                commemorations: comms,
                transferred_note: None,
            };
        } else {
            // Temporal feast wins
            let mut comms = Vec::new();
            // Sanctoral feast is commemorated if Class I, II, or III
            if s_class >= Class::III as i32 {
                comms.push(s.clone());
            }
            return DayResolution {
                principal: temporal_info,
                commemorations: comms,
                transferred_note: None,
            };
        }
    }

    // No sanctoral feast — temporal feast alone
    DayResolution {
        principal: temporal_info,
        commemorations: vec![],
        transferred_note: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::{compute_year, get_temporal};
    use crate::sanctoral::SanctoralFeast;

    #[test]
    fn test_easter_wins_over_sanctoral() {
        // Easter Sunday should always win, regardless of sanctoral feast
        let ly = compute_year(2026);
        let easter = ly.easter;
        let temporal = get_temporal(easter, &ly);

        // Create a hypothetical Class I sanctoral feast on Easter
        let sanctoral = Some(SanctoralFeast {
            name: "Hypothetical Feast".into(),
            class: Class::I,
            color: LiturgicalColor::White,
            do_key: "04-05".into(),
        });

        let result = resolve_day(easter, &temporal, sanctoral.as_ref());
        assert!(result.principal.name.contains("Easter"));
    }
}
