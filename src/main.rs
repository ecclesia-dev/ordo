// ordo — 1962 Roman Rite liturgical calendar for the terminal
//
// Usage:
//   ordo                  — today's feast
//   ordo <YYYY-MM-DD>     — feast for a specific date
//   ordo --month          — full month calendar (current month)
//   ordo --month <YYYY-MM> — full month calendar for a given month
//
// Data: reads feast names from Divinum Officium English data files.
// Set DIVINUM_OFFICIUM_DATA to override the default path.
//
// 1962 rubrics only. No Novus Ordo. No post-conciliar calendar changes.
// The 1960 Codex Rubricarum governs all precedence decisions.

mod calendar;
mod display;
mod rubrics;
mod sanctoral;

use chrono::{Datelike, Duration, Local, NaiveDate};
use std::env;
use std::path::PathBuf;

const DEFAULT_DO_PATH: &str = "/usr/local/share/divinum-officium";

fn get_do_path() -> PathBuf {
    env::var("DIVINUM_OFFICIUM_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_DO_PATH))
}

fn process_date(date: NaiveDate, do_path: &PathBuf, compact: bool) {
    let ly = calendar::year_for_date(date);

    let temporal = calendar::get_temporal(date, &ly);
    let sanctoral = sanctoral::get_sanctoral(date, Some(do_path.as_path()));
    let resolution = rubrics::resolve_day(date, &temporal, sanctoral.as_ref());
    let season = calendar::get_season(date, &ly);
    let fasting = calendar::get_fasting(date, &ly);

    if compact {
        display::print_day_compact(date, &resolution, &season, &fasting);
    } else {
        display::print_day(date, &resolution, &season, &fasting);
    }
}

fn print_month(year: i32, month: u32, do_path: &PathBuf) {
    let first_day = NaiveDate::from_ymd_opt(year, month, 1).expect("Invalid date");
    let last_day = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap() - Duration::days(1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap() - Duration::days(1)
    };

    let ly = calendar::year_for_date(first_day);
    let season = calendar::get_season(first_day, &ly);
    display::print_month_header(first_day, &season);

    let mut d = first_day;
    while d <= last_day {
        process_date(d, do_path, true);
        d += Duration::days(1);
    }
    println!();
}

fn print_usage() {
    eprintln!("ordo — 1962 Roman Rite liturgical calendar");
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  ordo                    today");
    eprintln!("  ordo <YYYY-MM-DD>       specific date");
    eprintln!("  ordo --month            current month");
    eprintln!("  ordo --month <YYYY-MM>  specific month");
    eprintln!();
    eprintln!("Environment:");
    eprintln!("  DIVINUM_OFFICIUM_DATA   path to divinum-officium-data (optional)");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let do_path = get_do_path();

    // Warn early if the data directory is missing so users know why names look generic
    if !do_path.exists() {
        eprintln!("Warning: Divinum Officium data not found at '{}'.", do_path.display());
        eprintln!("         Feast names will be generic placeholders.");
        eprintln!("         Set DIVINUM_OFFICIUM_DATA to your divinum-officium data root.");
        eprintln!();
    }

    match args.len() {
        // ordo (no args) — today
        1 => {
            let today = Local::now().date_naive();
            process_date(today, &do_path, false);
        }

        // ordo <arg>
        2 => {
            let arg = &args[1];
            if arg == "--month" {
                let today = Local::now().date_naive();
                print_month(today.year(), today.month(), &do_path);
            } else if arg == "--help" || arg == "-h" {
                print_usage();
            } else {
                // Try parsing as YYYY-MM-DD
                match NaiveDate::parse_from_str(arg, "%Y-%m-%d") {
                    Ok(date) => {
                        let y = date.year();
                        if !(1583..=9999).contains(&y) {
                            eprintln!("Error: year {} is out of supported range (1583–9999).", y);
                            std::process::exit(1);
                        }
                        process_date(date, &do_path, false);
                    }
                    Err(_) => {
                        eprintln!("Error: invalid date '{}'. Use YYYY-MM-DD format.", arg);
                        eprintln!("Run 'ordo --help' for usage.");
                        std::process::exit(1);
                    }
                }
            }
        }

        // ordo --month <YYYY-MM>
        3 => {
            if args[1] == "--month" {
                let month_str = &args[2];
                // Parse YYYY-MM
                let parts: Vec<&str> = month_str.splitn(2, '-').collect();
                if parts.len() == 2 {
                    let year: i32 = parts[0].parse().unwrap_or(0);
                    let month: u32 = parts[1].parse().unwrap_or(0);
                    if !(1583..=9999).contains(&year) {
                        eprintln!("Error: year {} is out of supported range (1583–9999).", year);
                        eprintln!("       The Gregorian calendar took effect in 1583.");
                        std::process::exit(1);
                    } else if month >= 1 && month <= 12 {
                        print_month(year, month, &do_path);
                    } else {
                        eprintln!("Error: invalid month '{}'. Use YYYY-MM format.", month_str);
                        std::process::exit(1);
                    }
                } else {
                    eprintln!("Error: invalid month '{}'. Use YYYY-MM format.", month_str);
                    std::process::exit(1);
                }
            } else {
                eprintln!("Error: unknown arguments. Run 'ordo --help' for usage.");
                std::process::exit(1);
            }
        }

        _ => {
            eprintln!("Error: too many arguments. Run 'ordo --help' for usage.");
            std::process::exit(1);
        }
    }
}
