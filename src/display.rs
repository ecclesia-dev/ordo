// display.rs — Terminal output for ordo
// Formats liturgical day information for human reading

use chrono::{Datelike, NaiveDate};
use crate::calendar::{FastingStatus, LiturgicalColor, Season};
use crate::rubrics::{CelebrationSource, DayResolution};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const WHITE_FG: &str = "\x1b[97m";
const WHITE_BG: &str = "\x1b[47m";
const RED_FG: &str = "\x1b[91m";
const GREEN_FG: &str = "\x1b[92m";
const PURPLE_FG: &str = "\x1b[95m";
const BLACK_FG: &str = "\x1b[90m";
const ROSE_FG: &str = "\x1b[35m";
const CYAN_FG: &str = "\x1b[96m";
const YELLOW_FG: &str = "\x1b[93m";

fn color_for(color: &LiturgicalColor) -> &'static str {
    match color {
        LiturgicalColor::White  => WHITE_FG,
        LiturgicalColor::Red    => RED_FG,
        LiturgicalColor::Green  => GREEN_FG,
        LiturgicalColor::Purple => PURPLE_FG,
        LiturgicalColor::Black  => BLACK_FG,
        LiturgicalColor::Rose   => ROSE_FG,
    }
}

fn color_block(color: &LiturgicalColor) -> &'static str {
    match color {
        LiturgicalColor::White  => "▓",
        LiturgicalColor::Red    => "▓",
        LiturgicalColor::Green  => "▓",
        LiturgicalColor::Purple => "▓",
        LiturgicalColor::Black  => "▓",
        LiturgicalColor::Rose   => "▓",
    }
}

/// Print a full day's liturgical information
pub fn print_day(
    date: NaiveDate,
    resolution: &DayResolution,
    season: &Season,
    fasting: &FastingStatus,
) {
    let p = &resolution.principal;
    let fg = color_for(&p.color);

    // ── Header: date ─────────────────────────────────────────────────────────
    let weekday = date.format("%A");
    let date_str = date.format("%B %-d, %Y");
    println!();
    println!(
        "{BOLD}{CYAN_FG}┌─ {} {} {}", weekday, date_str, 
        format!("A.D. {}", date.year())
    );
    println!("{RESET}");

    // ── Principal feast ───────────────────────────────────────────────────────
    let class_name = p.class.name();
    let color_name = p.color.name();
    let source_label = if p.source == CelebrationSource::Temporal {
        "Temporal"
    } else {
        "Sanctoral"
    };

    println!(
        "  {fg}{BOLD}{}{RESET}",
        p.name
    );
    println!(
        "  {YELLOW_FG}Rank:{RESET}   {} ({})",
        class_name, source_label
    );
    println!(
        "  {fg}{BOLD}{} {}{RESET}   {DIM}{}{RESET}",
        color_block(&p.color), color_block(&p.color),
        color_name
    );
    println!(
        "  {YELLOW_FG}Season:{RESET} {}",
        season.name()
    );

    // ── Commemorations ────────────────────────────────────────────────────────
    if !resolution.commemorations.is_empty() {
        println!();
        println!("  {DIM}Commemorations:{RESET}");
        for comm in &resolution.commemorations {
            let cfg = color_for(&comm.color);
            println!(
                "    {cfg}• {} {}{RESET}  ({}, {})",
                comm.name,
                RESET,
                comm.class.name(),
                comm.color.name()
            );
        }
    }

    // ── Transfer note ─────────────────────────────────────────────────────────
    if let Some(note) = &resolution.transferred_note {
        println!();
        println!("  {DIM}Note: {}{RESET}", note);
    }

    // ── Fasting ───────────────────────────────────────────────────────────────
    let fasting_str = match fasting {
        FastingStatus::None => format!("{DIM}—{RESET}"),
        FastingStatus::Abstinence => format!("{YELLOW_FG}Abstinence{RESET}"),
        FastingStatus::Fast => format!("{YELLOW_FG}Fast{RESET}"),
        FastingStatus::FastAndAbstinence => format!("{RED_FG}{BOLD}Fast & Abstinence{RESET}"),
    };
    println!();
    println!("  {YELLOW_FG}Fasting:{RESET} {}", fasting_str);

    println!();
    println!("{CYAN_FG}└────────────────────────────{RESET}");
    println!();
}

/// Print a compact one-line entry (for --month view)
pub fn print_day_compact(
    date: NaiveDate,
    resolution: &DayResolution,
    season: &Season,
    fasting: &FastingStatus,
) {
    let p = &resolution.principal;
    let fg = color_for(&p.color);
    let weekday_abbr = format!("{}", date.format("%a"));
    let day_num = date.day();

    let fasting_indicator = match fasting {
        FastingStatus::None => " ",
        FastingStatus::Abstinence => "†",
        FastingStatus::Fast => "✦",
        FastingStatus::FastAndAbstinence => "✦",
    };

    // Truncate feast name for compact view
    let name = &p.name;
    let name_display = if name.len() > 50 {
        format!("{}…", &name[..48])
    } else {
        name.clone()
    };

    println!(
        "  {DIM}{:3} {:2}{RESET} {fasting_indicator} {fg}{BOLD}{}{RESET}  {DIM}[{}]{RESET}",
        weekday_abbr,
        day_num,
        name_display,
        p.class.name()
    );

    // Show commemorations in compact mode
    for comm in &resolution.commemorations {
        let cfg = color_for(&comm.color);
        let cname = if comm.name.len() > 45 {
            format!("{}…", &comm.name[..43])
        } else {
            comm.name.clone()
        };
        println!(
            "           {DIM}⤷{RESET} {cfg}{}{RESET}  {DIM}[comm.]{RESET}",
            cname
        );
    }
}

/// Print the month header for --month view
pub fn print_month_header(date: NaiveDate, season: &Season) {
    let month_year = date.format("%B %Y");
    println!();
    println!("{BOLD}{CYAN_FG}═══ {} — {} ═══{RESET}", month_year, season.name());
    println!("{DIM}† = Abstinence   ✦ = Fast{RESET}");
    println!();
}
