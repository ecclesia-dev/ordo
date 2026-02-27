# ordo

A terminal liturgical calendar for the **1962 Roman Rite** (Usus Antiquior).

Displays the feast, class, liturgical color, season, and fasting status for any day according to the rubrics of the 1960 *Codex Rubricarum* and the 1962 *Missale Romanum*. No Novus Ordo. No post-conciliar calendar changes.

---

## Features

- Correct Easter date computation (Gregorian algorithm)
- All moveable feasts: Septuagesima, Ash Wednesday, Holy Week, Ascension, Pentecost, Trinity, Corpus Christi, Sacred Heart, Christ the King, Ember Days
- Temporal / sanctoral precedence rules per the 1960 *Codex Rubricarum* (Classes I–IV)
- Commemoration handling
- Fasting and abstinence status
- Feast names from [Divinum Officium](https://divinumofficium.com/) data files (when available)
- Full-month calendar view

---

## Data Dependency: Divinum Officium

`ordo` reads feast names from the [Divinum Officium](https://github.com/DivinumOfficium/divinum-officium) data files.
Without these files, the tool still works but displays generic placeholder names (e.g. `Feast (01-06)`).

To get full feast names, clone the Divinum Officium repository and point `ordo` at it:

```sh
git clone https://github.com/DivinumOfficium/divinum-officium.git
export DIVINUM_OFFICIUM_DATA=/path/to/divinum-officium
```

The default search path is `/usr/local/share/divinum-officium`. If the path does not exist, `ordo` will print a warning and continue with placeholder names.

---

## Build

```sh
cargo build --release
# Binary at: target/release/ordo
```

Requires Rust 1.70+ (edition 2021). Only dependency: `chrono`.

---

## Usage

```sh
# Today's feast
ordo

# Feast for a specific date (Gregorian calendar, 1583–9999)
ordo 2026-04-05

# Full month calendar (current month)
ordo --month

# Full month calendar for a specific month
ordo --month 2026-04

# Help
ordo --help
```

### Environment Variables

| Variable | Description |
|---|---|
| `DIVINUM_OFFICIUM_DATA` | Path to the root of a divinum-officium data checkout. Overrides the default `/usr/local/share/divinum-officium`. |

### Year Range

Supported years: **1583–9999** (Gregorian calendar). Pre-Gregorian dates are not supported.

---

## Output Example

```
┌─ Sunday April 5, 2026 A.D.

  Easter Sunday — Dominica Resurrectionis
  Rank:   I classis (Temporal)
  ▓ ▓   White
  Season: Eastertide

  Fasting: Fast & Abstinence

└────────────────────────────
```

---

## Rubrical Scope

- **Calendar:** 1962 *Missale Romanum*
- **Rubrics:** 1960 *Codex Rubricarum* (Johannine reforms, effective 1961)
- **Octaves:** Only Easter and Pentecost octaves retained (per 1955 Pius XII reform)
- **Sanctoral data:** English names from Divinum Officium data files; ranks from the 1962 calendar
- **Fasting:** Per 1962 disciplines — Fridays (abstinence), Ember Days, Ash Wednesday, Holy Saturday, Good Friday

---

## Credits

Built by the **Ecclesia Dev agent team**.  
*Ad maiorem Dei gloriam.*
