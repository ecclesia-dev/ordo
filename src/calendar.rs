// calendar.rs — Temporal cycle logic for the 1962 Roman Rite
// Computes Easter, all moveable feasts, seasons, and temporal feast data.

use chrono::{Datelike, Duration, NaiveDate, Weekday};

#[derive(Debug, Clone, PartialEq)]
pub enum Season {
    Advent,
    Christmas,        // Dec 25 through Jan 5
    Epiphany,         // Jan 6 through day before Septuagesima
    Septuagesima,     // Septuagesima through Ash Wednesday eve
    Lent,             // Ash Wednesday through Passion Sunday eve
    Passiontide,      // Passion Sunday through Palm Sunday eve
    HolyWeek,         // Palm Sunday through Holy Saturday
    Eastertide,       // Easter Sunday through Pentecost Saturday
    Pentecost,        // Pentecost Sunday through Advent I eve
}

impl Season {
    pub fn name(&self) -> &'static str {
        match self {
            Season::Advent       => "Advent",
            Season::Christmas    => "Christmastide",
            Season::Epiphany     => "Time after Epiphany",
            Season::Septuagesima => "Septuagesimtide",
            Season::Lent         => "Lent",
            Season::Passiontide  => "Passiontide",
            Season::HolyWeek     => "Holy Week",
            Season::Eastertide   => "Eastertide",
            Season::Pentecost    => "Time after Pentecost",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[allow(dead_code)]
pub enum Class {
    I   = 4,
    II  = 3,
    III = 2,
    IV  = 1,
    Feria = 0,  // Reserved for purely feria days; not yet constructed in this version
}

impl Class {
    pub fn name(&self) -> &'static str {
        match self {
            Class::I     => "I classis",
            Class::II    => "II classis",
            Class::III   => "III classis",
            Class::IV    => "IV classis",
            Class::Feria => "Feria",
        }
    }

    #[allow(dead_code)]
    pub fn from_priority(p: f64) -> Class {
        if p >= 6.0 { Class::I }
        else if p >= 4.5 { Class::II }
        else if p >= 2.0 { Class::III }
        else { Class::IV }
    }
}

#[derive(Debug, Clone)]
pub enum LiturgicalColor {
    White,
    Red,
    Green,
    Purple,
    Black,
    Rose,
}

impl LiturgicalColor {
    pub fn name(&self) -> &'static str {
        match self {
            LiturgicalColor::White  => "White",
            LiturgicalColor::Red    => "Red",
            LiturgicalColor::Green  => "Green",
            LiturgicalColor::Purple => "Purple (Violet)",
            LiturgicalColor::Black  => "Black",
            LiturgicalColor::Rose   => "Rose",
        }
    }
    #[allow(dead_code)]
    pub fn symbol(&self) -> &'static str {
        match self {
            LiturgicalColor::White  => "⬜",
            LiturgicalColor::Red    => "🟥",
            LiturgicalColor::Green  => "🟩",
            LiturgicalColor::Purple => "🟪",
            LiturgicalColor::Black  => "⬛",
            LiturgicalColor::Rose   => "🌸",
        }
    }
}

#[derive(Debug, Clone)]
pub enum FastingStatus {
    None,
    Abstinence,
    Fast,
    FastAndAbstinence,
}

impl FastingStatus {
    #[allow(dead_code)]
    pub fn name(&self) -> &'static str {
        match self {
            FastingStatus::None             => "None",
            FastingStatus::Abstinence       => "Abstinence",
            FastingStatus::Fast             => "Fast",
            FastingStatus::FastAndAbstinence => "Fast and Abstinence",
        }
    }
}

/// All computed moveable dates for a given year
#[derive(Debug, Clone)]
pub struct LiturgicalYear {
    pub year: i32,
    pub easter: NaiveDate,
    pub septuagesima: NaiveDate,
    pub ash_wednesday: NaiveDate,
    pub passion_sunday: NaiveDate,
    pub palm_sunday: NaiveDate,
    pub holy_thursday: NaiveDate,
    pub good_friday: NaiveDate,
    pub holy_saturday: NaiveDate,
    pub low_sunday: NaiveDate,
    pub ascension: NaiveDate,
    pub pentecost: NaiveDate,
    pub trinity: NaiveDate,
    pub corpus_christi: NaiveDate,
    pub sacred_heart: NaiveDate,
    pub christ_king: NaiveDate,  // Last Sunday of October in 1962
    pub advent1: NaiveDate,
    #[allow(dead_code)]
    pub gaudete: NaiveDate,      // 3rd Sunday of Advent (used internally; exposed for future callers)
    // Ember days
    pub ember_lent: [NaiveDate; 3],     // Wed, Fri, Sat
    pub ember_pentecost: [NaiveDate; 3],
    pub ember_september: [NaiveDate; 3],
    pub ember_advent: [NaiveDate; 3],
}

/// Anonymous Gregorian Easter algorithm
pub fn compute_easter(year: i32) -> NaiveDate {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = ((h + l - 7 * m + 114) % 31) + 1;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32).unwrap()
}

/// Next weekday strictly after a given date
fn next_weekday_after(date: NaiveDate, wd: Weekday) -> NaiveDate {
    let mut d = date + Duration::days(1);
    while d.weekday() != wd {
        d += Duration::days(1);
    }
    d
}

/// Compute all the moveable feast dates for the liturgical year containing `year`
pub fn compute_year(year: i32) -> LiturgicalYear {
    let easter = compute_easter(year);
    let septuagesima = easter - Duration::days(63);
    let ash_wednesday = easter - Duration::days(46);
    let passion_sunday = easter - Duration::days(14);
    let palm_sunday = easter - Duration::days(7);
    let holy_thursday = easter - Duration::days(3);
    let good_friday = easter - Duration::days(2);
    let holy_saturday = easter - Duration::days(1);
    let low_sunday = easter + Duration::days(7);
    let ascension = easter + Duration::days(39);
    let pentecost = easter + Duration::days(49);
    let trinity = pentecost + Duration::days(7);
    let corpus_christi = pentecost + Duration::days(11); // Thursday after Trinity
    let sacred_heart = pentecost + Duration::days(19);   // Friday after 2nd Sun after Pent

    // Christ the King: last Sunday of October in the 1962 calendar
    // (Traditional: last Sunday of October, per Quas Primas 1925 / 1960 rubrics)
    let oct31 = NaiveDate::from_ymd_opt(year, 10, 31).unwrap();
    let mut christ_king = oct31;
    while christ_king.weekday() != Weekday::Sun {
        christ_king -= Duration::days(1);
    }

    // Advent I: Sunday nearest to Nov 30, on or before Dec 3
    let dec3 = NaiveDate::from_ymd_opt(year, 12, 3).unwrap();
    let mut advent1 = dec3;
    while advent1.weekday() != Weekday::Sun {
        advent1 -= Duration::days(1);
    }

    // Gaudete Sunday = 3rd Sunday of Advent
    let gaudete = advent1 + Duration::days(14);

    // Ember Days
    // Lent: Wed, Fri, Sat of the week AFTER Ash Wednesday (the first complete week of Lent)
    // These are the same week as the first Sunday of Lent
    // Actually: Lenten Ember Days are Wed, Fri, Sat after Ash Wednesday (the Ash Wednesday week)
    // Per 1962 calendar: Wed, Fri, Sat of the first week of Lent = week beginning after Ash Wednesday
    // Ash Wednesday = Day 0, next Sun = Day 4, Ember Wed = Day 7+3 = no...
    // Traditional: Ember Wed of Lent = Wed after 1st Sunday of Lent
    let first_sun_lent = ash_wednesday + Duration::days(4);
    // Per traditional 1962: Quatuor Anni Tempora in Lent = Wed, Fri, Sat AFTER 1st Sunday of Lent
    let ember_lent = [
        next_weekday_after(first_sun_lent - Duration::days(1), Weekday::Wed),
        next_weekday_after(first_sun_lent - Duration::days(1), Weekday::Fri),
        next_weekday_after(first_sun_lent - Duration::days(1), Weekday::Sat),
    ];

    // Pentecost Ember Days: Wed, Fri, Sat after Pentecost Sunday
    let ember_pentecost = [
        next_weekday_after(pentecost, Weekday::Wed),
        next_weekday_after(pentecost, Weekday::Fri),
        next_weekday_after(pentecost, Weekday::Sat),
    ];

    // September Ember Days: Wed, Fri, Sat after September 14 (Holy Cross)
    let holy_cross = NaiveDate::from_ymd_opt(year, 9, 14).unwrap();
    let ember_september = [
        next_weekday_after(holy_cross, Weekday::Wed),
        next_weekday_after(holy_cross, Weekday::Fri),
        next_weekday_after(holy_cross, Weekday::Sat),
    ];

    // Advent Ember Days: Wed, Fri, Sat after 3rd Sunday of Advent (Gaudete)
    let ember_advent = [
        next_weekday_after(gaudete, Weekday::Wed),
        next_weekday_after(gaudete, Weekday::Fri),
        next_weekday_after(gaudete, Weekday::Sat),
    ];

    LiturgicalYear {
        year,
        easter,
        septuagesima,
        ash_wednesday,
        passion_sunday,
        palm_sunday,
        holy_thursday,
        good_friday,
        holy_saturday,
        low_sunday,
        ascension,
        pentecost,
        trinity,
        corpus_christi,
        sacred_heart,
        christ_king,
        advent1,
        gaudete,
        ember_lent,
        ember_pentecost,
        ember_september,
        ember_advent,
    }
}

/// Get the liturgical year data relevant for a given date
/// (The liturgical year starts on Advent I, so we may need previous year's data)
pub fn year_for_date(date: NaiveDate) -> LiturgicalYear {
    let y = date.year();
    let ly = compute_year(y);
    // The liturgical year begins on Advent I.  A date on or after Advent I
    // belongs to the NEXT liturgical year (e.g. Advent 2025 uses 2026 Easter).
    if date >= ly.advent1 {
        compute_year(y + 1)
    } else {
        ly
    }
}

/// Determine the liturgical season for a date
pub fn get_season(date: NaiveDate, ly: &LiturgicalYear) -> Season {
    let prev_ly = compute_year(ly.year - 1);

    // Check if in previous year's Advent (Dec of prior year)
    if date >= prev_ly.advent1 && date < NaiveDate::from_ymd_opt(ly.year, 12, 25).unwrap() {
        if date.year() == ly.year - 1 {
            return Season::Advent;
        }
    }

    let jan6 = NaiveDate::from_ymd_opt(ly.year, 1, 6).unwrap();

    // Check Christmas season (Dec 25 through Jan 5)
    // Also includes Jan 1-5 of same calendar year
    if date.month() == 12 && date.day() >= 25 {
        return Season::Christmas;
    }
    if date.month() == 1 && date.day() <= 5 {
        return Season::Christmas;
    }

    // Epiphany through Septuagesima eve
    if date >= jan6 && date < ly.septuagesima {
        return Season::Epiphany;
    }

    // Septuagesima through Ash Wed eve
    if date >= ly.septuagesima && date < ly.ash_wednesday {
        return Season::Septuagesima;
    }

    // Lent: Ash Wed through Passion Sunday eve
    if date >= ly.ash_wednesday && date < ly.passion_sunday {
        return Season::Lent;
    }

    // Passiontide: Passion Sunday through Palm Sunday eve
    if date >= ly.passion_sunday && date < ly.palm_sunday {
        return Season::Passiontide;
    }

    // Holy Week: Palm Sunday through Holy Saturday
    if date >= ly.palm_sunday && date <= ly.holy_saturday {
        return Season::HolyWeek;
    }

    // Eastertide: Easter through Pentecost Saturday
    if date >= ly.easter && date < ly.pentecost + Duration::days(7) {
        return Season::Eastertide;
    }

    // Pentecost: Pentecost Sunday through Advent I eve
    if date >= ly.pentecost {
        if date < ly.advent1 {
            return Season::Pentecost;
        } else {
            return Season::Advent;
        }
    }

    // Advent (current year's)
    if date >= ly.advent1 {
        return Season::Advent;
    }

    // Fallback
    Season::Pentecost
}

/// A feast from the temporal cycle
#[derive(Debug, Clone)]
pub struct TemporalFeast {
    pub name: String,
    pub class: Class,
    pub color: LiturgicalColor,
    #[allow(dead_code)]
    pub season: Season,           // Stored for future use; season is currently queried separately
    pub is_sunday: bool,
    pub is_privileged_feria: bool,
}

/// Compute the temporal cycle feast for a given date
pub fn get_temporal(date: NaiveDate, ly: &LiturgicalYear) -> TemporalFeast {
    let season = get_season(date, ly);
    let is_sun = date.weekday() == Weekday::Sun;
    let days_from_easter = (date - ly.easter).num_days();

    // ── Easter Week (I classis throughout) ───────────────────────────────────
    if date == ly.easter {
        return TemporalFeast {
            name: "Easter Sunday — Dominica Resurrectionis".into(),
            class: Class::I,
            color: LiturgicalColor::White,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }
    if days_from_easter > 0 && days_from_easter <= 6 {
        let names = ["", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
        return TemporalFeast {
            name: format!("{} of Easter Week", names[days_from_easter as usize]),
            class: Class::I,
            color: LiturgicalColor::White,
            season,
            is_sunday: false,
            is_privileged_feria: true,
        };
    }

    // ── Low Sunday (II classis) ───────────────────────────────────────────────
    if date == ly.low_sunday {
        return TemporalFeast {
            name: "Low Sunday (Dominica in Albis)".into(),
            class: Class::II,
            color: LiturgicalColor::White,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // ── Ascension (I classis) ─────────────────────────────────────────────────
    if date == ly.ascension {
        return TemporalFeast {
            name: "Ascension of Our Lord".into(),
            class: Class::I,
            color: LiturgicalColor::White,
            season,
            is_sunday: false,
            is_privileged_feria: false,
        };
    }

    // ── Pentecost (I classis, privileged octave) ──────────────────────────────
    if date == ly.pentecost {
        return TemporalFeast {
            name: "Pentecost Sunday".into(),
            class: Class::I,
            color: LiturgicalColor::Red,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // ── Pentecost octave days (I classis) ─────────────────────────────────────
    let days_from_pent = (date - ly.pentecost).num_days();
    if days_from_pent > 0 && days_from_pent < 7 {
        let names = ["", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
        return TemporalFeast {
            name: format!("{} within the Octave of Pentecost", names[days_from_pent as usize]),
            class: Class::I,
            color: LiturgicalColor::Red,
            season,
            is_sunday: false,
            is_privileged_feria: true,
        };
    }

    // ── Trinity Sunday (I classis) ────────────────────────────────────────────
    if date == ly.trinity {
        return TemporalFeast {
            name: "Trinity Sunday".into(),
            class: Class::I,
            color: LiturgicalColor::White,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // ── Corpus Christi (I classis) ────────────────────────────────────────────
    if date == ly.corpus_christi {
        return TemporalFeast {
            name: "Corpus Christi".into(),
            class: Class::I,
            color: LiturgicalColor::White,
            season,
            is_sunday: false,
            is_privileged_feria: false,
        };
    }

    // ── Sacred Heart (I classis) ──────────────────────────────────────────────
    if date == ly.sacred_heart {
        return TemporalFeast {
            name: "Most Sacred Heart of Jesus".into(),
            class: Class::I,
            color: LiturgicalColor::White,
            season,
            is_sunday: false,
            is_privileged_feria: false,
        };
    }

    // ── Christ the King (I classis in 1962) ──────────────────────────────────
    if date == ly.christ_king {
        return TemporalFeast {
            name: "Our Lord Jesus Christ, King".into(),
            class: Class::I,
            color: LiturgicalColor::White,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // ── Palm Sunday (I classis) ───────────────────────────────────────────────
    if date == ly.palm_sunday {
        return TemporalFeast {
            name: "Palm Sunday (Dominica in Palmis)".into(),
            class: Class::I,
            color: LiturgicalColor::Purple,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // ── Holy Week ferias ──────────────────────────────────────────────────────
    if date == ly.holy_thursday {
        return TemporalFeast {
            name: "Feria Quinta in Coena Domini (Holy Thursday)".into(),
            class: Class::I,
            color: LiturgicalColor::White,
            season,
            is_sunday: false,
            is_privileged_feria: true,
        };
    }
    if date == ly.good_friday {
        return TemporalFeast {
            name: "Feria Sexta in Passione et Morte Domini (Good Friday)".into(),
            class: Class::I,
            color: LiturgicalColor::Black,
            season,
            is_sunday: false,
            is_privileged_feria: true,
        };
    }
    if date == ly.holy_saturday {
        return TemporalFeast {
            name: "Sabbato Sancto (Holy Saturday)".into(),
            class: Class::I,
            color: LiturgicalColor::Purple,
            season,
            is_sunday: false,
            is_privileged_feria: true,
        };
    }

    // ── Ash Wednesday (I classis) ─────────────────────────────────────────────
    if date == ly.ash_wednesday {
        return TemporalFeast {
            name: "Ash Wednesday (Dies Cinerum)".into(),
            class: Class::I,
            color: LiturgicalColor::Purple,
            season,
            is_sunday: false,
            is_privileged_feria: true,
        };
    }

    // ── Passion Sunday (I classis) ────────────────────────────────────────────
    if date == ly.passion_sunday {
        return TemporalFeast {
            name: "Passion Sunday (Dominica Passionis)".into(),
            class: Class::I,
            color: LiturgicalColor::Purple,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // ── Advent I (I classis) ──────────────────────────────────────────────────
    if date == ly.advent1 {
        return TemporalFeast {
            name: "First Sunday of Advent".into(),
            class: Class::I,
            color: LiturgicalColor::Purple,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // ── Now handle the recurring patterns ────────────────────────────────────

    // Eastertide Sundays after Low Sunday (II classis)
    if is_sun && days_from_easter > 7 && days_from_easter < 49 {
        let week = days_from_easter / 7;
        let name = match week {
            2 => "Second Sunday after Easter (Good Shepherd)".into(),
            3 => "Third Sunday after Easter".into(),
            4 => "Fourth Sunday after Easter".into(),
            5 => "Fifth Sunday after Easter".into(),
            6 => "Sixth Sunday after Easter".into(),  // Ascension octave suppressed 1955; no octave designation in 1962
            _ => format!("{}th Sunday after Easter", week),
        };
        return TemporalFeast {
            name,
            class: Class::II,
            color: LiturgicalColor::White,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // Ferias after Ascension (days 40–48 from Easter, excluding Ascension on day 39)
    // The Ascension Octave was suppressed by Pius XII in 1955 (Maxima Redemptionis Nostrae Mysteria).
    // In the 1962 calendar these are ordinary Eastertide ferias, Class IV — no octave designation.
    if days_from_easter > 39 && days_from_easter < 49 && !is_sun {
        let feria_num = days_from_easter - 39; // 1 = Friday after Ascension, etc.
        let name = match feria_num {
            1 => "Friday after Ascension".into(),
            2 => "Saturday after Ascension".into(),
            3 => "Monday after Ascension".into(),
            4 => "Tuesday after Ascension".into(),
            5 => "Wednesday after Ascension".into(),
            6 => "Thursday after Ascension".into(),
            7 => "Friday after Ascension (2nd)".into(),
            8 => "Saturday after Ascension (2nd)".into(),
            _ => format!("Feria {} after Ascension", feria_num),
        };
        return TemporalFeast {
            name,
            class: Class::IV,
            color: LiturgicalColor::White,
            season,
            is_sunday: false,
            is_privileged_feria: false,
        };
    }

    // Eastertide ferias (general fallback, Class IV)
    if !is_sun && days_from_easter > 6 && days_from_easter < 49 {
        return TemporalFeast {
            name: "Feria in Eastertide".into(),
            class: Class::IV,
            color: LiturgicalColor::White,
            season,
            is_sunday: false,
            is_privileged_feria: false,
        };
    }

    // Holy Week Mon/Tue/Wed (II classis)
    if date > ly.palm_sunday && date < ly.holy_thursday {
        let days = (date - ly.palm_sunday).num_days();
        let name = match days {
            1 => "Monday of Holy Week",
            2 => "Tuesday of Holy Week",
            3 => "Wednesday of Holy Week",
            _ => "Holy Week Feria",
        };
        return TemporalFeast {
            name: name.into(),
            class: Class::II,
            color: LiturgicalColor::Purple,
            season,
            is_sunday: false,
            is_privileged_feria: true,
        };
    }

    // Passion Week ferias (II classis)
    if date > ly.passion_sunday && date < ly.palm_sunday && !is_sun {
        return TemporalFeast {
            name: "Feria of Passiontide".into(),
            class: Class::II,
            color: LiturgicalColor::Purple,
            season,
            is_sunday: false,
            is_privileged_feria: false,
        };
    }

    // Lent Sundays (II classis) — Sundays 1-4 of Lent
    if is_sun && date > ly.ash_wednesday && date < ly.passion_sunday {
        let first_sun_lent = ly.ash_wednesday + Duration::days(4);
        let week = ((date - first_sun_lent).num_days() / 7) + 1;
        let name = match week {
            1 => "First Sunday of Lent".into(),
            2 => "Second Sunday of Lent".into(),
            3 => "Third Sunday of Lent".into(),
            4 => "Fourth Sunday of Lent (Laetare)".into(),
            _ => format!("{}th Sunday of Lent", week),
        };
        let color = if week == 4 { LiturgicalColor::Rose } else { LiturgicalColor::Purple };
        return TemporalFeast {
            name,
            class: Class::II,
            color,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // Lenten ferias (III/IV classis — privileged ferias are III)
    if !is_sun && date > ly.ash_wednesday && date < ly.passion_sunday {
        return TemporalFeast {
            name: "Feria in Lent".into(),
            class: Class::III,
            color: LiturgicalColor::Purple,
            season,
            is_sunday: false,
            is_privileged_feria: false,
        };
    }

    // Septuagesima Sundays (II classis)
    if is_sun && date >= ly.septuagesima && date < ly.ash_wednesday {
        let name = if date == ly.septuagesima {
            "Septuagesima Sunday".into()
        } else if date == ly.septuagesima + Duration::days(7) {
            "Sexagesima Sunday".into()
        } else {
            "Quinquagesima Sunday".into()
        };
        return TemporalFeast {
            name,
            class: Class::II,
            color: LiturgicalColor::Purple,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // Septuagesima ferias (IV classis)
    if !is_sun && date >= ly.septuagesima && date < ly.ash_wednesday {
        return TemporalFeast {
            name: "Feria in Septuagesimtide".into(),
            class: Class::IV,
            color: LiturgicalColor::Purple,
            season,
            is_sunday: false,
            is_privileged_feria: false,
        };
    }

    // ── Advent Sundays ────────────────────────────────────────────────────────
    if is_sun && date >= ly.advent1 {
        let weeks = (((date - ly.advent1).num_days()) / 7) + 1;
        let name = match weeks {
            1 => "First Sunday of Advent".into(),  // Already handled above
            2 => "Second Sunday of Advent".into(),
            3 => "Third Sunday of Advent (Gaudete)".into(),
            4 => "Fourth Sunday of Advent".into(),
            _ => format!("{}th Sunday of Advent", weeks),
        };
        let color = if weeks == 3 { LiturgicalColor::Rose } else { LiturgicalColor::Purple };
        let class = if weeks == 1 { Class::I } else { Class::II };
        return TemporalFeast {
            name,
            class,
            color,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // ── Advent ferias ─────────────────────────────────────────────────────────
    if !is_sun && date >= ly.advent1 {
        return TemporalFeast {
            name: "Feria in Advent".into(),
            class: Class::III,
            color: LiturgicalColor::Purple,
            season,
            is_sunday: false,
            is_privileged_feria: false,
        };
    }

    // ── After Epiphany Sundays (III classis) ──────────────────────────────────
    let jan6 = NaiveDate::from_ymd_opt(ly.year, 1, 6).unwrap();
    if is_sun && date > jan6 && date < ly.septuagesima {
        let mut first_sun = jan6;
        while first_sun.weekday() != Weekday::Sun {
            first_sun += Duration::days(1);
        }
        let week = ((date - first_sun).num_days() / 7) + 1;
        let name = match week {
            1 => "Holy Family Sunday".into(),
            2 => "Second Sunday after Epiphany".into(),
            3 => "Third Sunday after Epiphany".into(),
            4 => "Fourth Sunday after Epiphany".into(),
            5 => "Fifth Sunday after Epiphany".into(),
            6 => "Sixth Sunday after Epiphany".into(),
            _ => format!("{}th Sunday after Epiphany", week),
        };
        return TemporalFeast {
            name,
            class: Class::III,
            color: LiturgicalColor::White,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // Epiphany ferias (IV classis)
    if !is_sun && date > jan6 && date < ly.septuagesima {
        return TemporalFeast {
            name: "Feria in Time after Epiphany".into(),
            class: Class::IV,
            color: LiturgicalColor::Green,
            season,
            is_sunday: false,
            is_privileged_feria: false,
        };
    }

    // ── After Pentecost Sundays (III classis) ─────────────────────────────────
    if is_sun && date > ly.trinity && date < ly.advent1 {
        let weeks = ((date - ly.pentecost).num_days() / 7) as i32;
        let name = format!("{}th Sunday after Pentecost", weeks);
        return TemporalFeast {
            name,
            class: Class::III,
            color: LiturgicalColor::Green,
            season,
            is_sunday: true,
            is_privileged_feria: false,
        };
    }

    // After Pentecost ferias (IV classis)
    if !is_sun && date > ly.pentecost + Duration::days(7) && date < ly.advent1 {
        return TemporalFeast {
            name: "Feria after Pentecost".into(),
            class: Class::IV,
            color: LiturgicalColor::Green,
            season,
            is_sunday: false,
            is_privileged_feria: false,
        };
    }

    // Christmas season ferias
    if date.month() == 12 && date.day() > 25 {
        return TemporalFeast {
            name: format!("Day {} within the Octave of Christmas", date.day() - 24),
            class: Class::II,
            color: LiturgicalColor::White,
            season: Season::Christmas,
            is_sunday: is_sun,
            is_privileged_feria: false,
        };
    }
    if date.month() == 1 && date.day() < 6 && date.day() > 1 {
        return TemporalFeast {
            name: format!("Day within the Octave of Christmas (Jan {})", date.day()),
            class: Class::II,
            color: LiturgicalColor::White,
            season: Season::Christmas,
            is_sunday: is_sun,
            is_privileged_feria: false,
        };
    }

    // Fallback
    TemporalFeast {
        name: format!("Feria ({})", date.format("%A")),
        class: Class::IV,
        color: LiturgicalColor::Green,
        season,
        is_sunday: is_sun,
        is_privileged_feria: false,
    }
}

/// Compute fasting/abstinence status for a date per 1962 Roman Rite rules
pub fn get_fasting(date: NaiveDate, ly: &LiturgicalYear) -> FastingStatus {
    // Good Friday — stricter fast
    if date == ly.good_friday {
        return FastingStatus::FastAndAbstinence;
    }
    // Holy Saturday
    if date == ly.holy_saturday {
        return FastingStatus::FastAndAbstinence;
    }
    // Ash Wednesday
    if date == ly.ash_wednesday {
        return FastingStatus::FastAndAbstinence;
    }

    // Ember Days (fast and abstinence — Wed and Sat; abstinence on Friday)
    let all_ember: Vec<NaiveDate> = ly.ember_lent.iter()
        .chain(ly.ember_pentecost.iter())
        .chain(ly.ember_september.iter())
        .chain(ly.ember_advent.iter())
        .cloned()
        .collect();

    for ember in &all_ember {
        if date == *ember {
            // Ember Fridays: abstinence; Ember Wed and Sat: fast and abstinence
            match date.weekday() {
                Weekday::Fri => return FastingStatus::FastAndAbstinence,
                _ => return FastingStatus::FastAndAbstinence,
            }
        }
    }

    // All Fridays: abstinence
    if date.weekday() == Weekday::Fri {
        return FastingStatus::Abstinence;
    }

    // Vigil of Christmas (Dec 24) — fast in 1962
    let dec24 = NaiveDate::from_ymd_opt(date.year(), 12, 24);
    if let Some(d) = dec24 {
        if date == d {
            return FastingStatus::Fast;
        }
    }

    // Vigil of Pentecost — fast in 1962 (Saturday before Pentecost = ember Saturday = already covered)
    // Actually in 1962, the Vigil of Pentecost (Sat before) = Ember Saturday = covered above

    FastingStatus::None
}
