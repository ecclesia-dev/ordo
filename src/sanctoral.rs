// sanctoral.rs — 1962 sanctoral calendar
// Reads feast names from Divinum Officium data, supplements with hardcoded 1962 ranks.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::Datelike;
use crate::calendar::{Class, LiturgicalColor};

#[derive(Debug, Clone)]
pub struct SanctoralFeast {
    pub name: String,
    pub class: Class,
    pub color: LiturgicalColor,
    #[allow(dead_code)]
    pub do_key: String,  // e.g. "01-06" — stored for future DO data integration
}

/// Parse a Divinum Officium Sancti text file.
/// Returns (name, priority) where priority is the DO numeric priority (or None if not in [Rank]).
fn parse_do_sancti_file(path: &Path) -> Option<(String, Option<f64>)> {
    let content = fs::read_to_string(path).ok()?;
    let mut name: Option<String> = None;
    let mut priority: Option<f64> = None;

    let mut lines = content.lines();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed == "[Rank]" {
            if let Some(rank_line) = lines.next() {
                let parts: Vec<&str> = rank_line.split(";;").collect();
                if parts.len() >= 3 {
                    if name.is_none() {
                        // Extract name from rank line (the first field, trim parentheticals and Latin alternatives)
                        let raw_name = parts[0].trim();
                        // Take the first non-empty alternative (before any newline/alternative marker)
                        name = Some(clean_feast_name(raw_name));
                    }
                    let prio_str = parts[2].trim();
                    priority = prio_str.parse::<f64>().ok();
                }
            }
        } else if trimmed == "[Officium]" {
            if let Some(name_line) = lines.next() {
                let candidate = name_line.trim();
                // Some files have rubric conditionals like "(sed rubrica 1570...)" on first line
                // Take it as the name and clean it up
                if name.is_none() && !candidate.is_empty() && !candidate.starts_with('(') {
                    name = Some(clean_feast_name(candidate));
                } else if name.is_none() {
                    // Try next line
                    if let Some(alt_line) = lines.next() {
                        let alt = alt_line.trim();
                        if !alt.is_empty() && !alt.starts_with('[') {
                            name = Some(clean_feast_name(alt));
                        }
                    }
                }
            }
        }
    }

    name.map(|n| (n, priority))
}

fn clean_feast_name(s: &str) -> String {
    // Remove rubric conditionals like "(sed rubrica 1570 aut...)"
    let s = s.trim();
    // If line starts with parenthetical, skip it
    if s.starts_with('(') {
        // Try to get text after the closing paren
        if let Some(end) = s.find(')') {
            return s[end + 1..].trim().to_string();
        }
    }
    s.to_string()
}

/// The 1962 sanctoral calendar — hardcoded classes for all calendar days.
/// Format: ("MM-DD", Class, Color, description for validation)
/// Only includes dates that have feasts in the 1962 calendar.
/// Many Doctors/Confessors/Virgins/Martyrs are Class III unless specified.
fn sanctoral_rank_1962(key: &str) -> Option<(Class, LiturgicalColor)> {
    match key {
        // JANUARY
        "01-01" => Some((Class::II, LiturgicalColor::White)),   // Circumcision
        "01-02" => Some((Class::III, LiturgicalColor::White)),  // Holy Name (moved to 2nd Sun after Ep, Jan 2 is SS. Martyrs)
        "01-13" => Some((Class::II, LiturgicalColor::White)),   // Baptism of Our Lord / Octave of Epiphany (Holy Family)
        "01-14" => Some((Class::III, LiturgicalColor::White)),  // St. Hilary
        "01-15" => Some((Class::III, LiturgicalColor::Red)),    // St. Paul the Hermit
        "01-16" => Some((Class::IV, LiturgicalColor::Red)),     // St. Marcellus I
        "01-17" => Some((Class::III, LiturgicalColor::White)),  // St. Anthony, Abbot
        "01-18" => Some((Class::III, LiturgicalColor::White)),  // Chair of St. Peter at Rome
        "01-19" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Marius etc.
        "01-20" => Some((Class::III, LiturgicalColor::Red)),    // Sts. Fabian & Sebastian
        "01-21" => Some((Class::III, LiturgicalColor::Red)),    // St. Agnes
        "01-22" => Some((Class::III, LiturgicalColor::Red)),    // Sts. Vincent & Anastasius
        "01-23" => Some((Class::III, LiturgicalColor::White)),  // St. Raymond of Peñafort
        "01-24" => Some((Class::III, LiturgicalColor::Red)),    // St. Timothy
        "01-25" => Some((Class::II, LiturgicalColor::White)),   // Conversion of St. Paul
        "01-26" => Some((Class::III, LiturgicalColor::Red)),    // St. Polycarp
        "01-27" => Some((Class::III, LiturgicalColor::White)),  // St. John Chrysostom
        "01-28" => Some((Class::III, LiturgicalColor::White)),  // St. Peter Nolasco
        "01-29" => Some((Class::III, LiturgicalColor::White)),  // St. Francis de Sales
        "01-30" => Some((Class::IV, LiturgicalColor::Red)),     // St. Martina
        "01-31" => Some((Class::III, LiturgicalColor::White)),  // St. John Bosco

        // FEBRUARY
        "02-01" => Some((Class::IV, LiturgicalColor::White)),   // St. Ignatius of Antioch
        "02-02" => Some((Class::II, LiturgicalColor::White)),   // Purification (Candlemas)
        "02-03" => Some((Class::III, LiturgicalColor::Red)),    // St. Blase
        "02-04" => Some((Class::III, LiturgicalColor::White)),  // St. Andrew Corsini
        "02-05" => Some((Class::III, LiturgicalColor::Red)),    // St. Agatha
        "02-06" => Some((Class::III, LiturgicalColor::Red)),    // Sts. Paul Miki etc.
        "02-07" => Some((Class::IV, LiturgicalColor::White)),   // St. Romuald
        "02-08" => Some((Class::IV, LiturgicalColor::White)),   // St. John of Matha
        "02-09" => Some((Class::III, LiturgicalColor::White)),  // St. Cyril of Alexandria (Bishop-Doctor-Confessor, not Martyr)
        "02-10" => Some((Class::III, LiturgicalColor::White)),  // St. Scholastica (Virgin-Abbess, not Martyr)
        "02-11" => Some((Class::III, LiturgicalColor::White)),  // Apparition of BVM (Lourdes)
        "02-14" => Some((Class::III, LiturgicalColor::Red)),    // St. Valentine
        "02-15" => Some((Class::IV, LiturgicalColor::White)),   // Sts. Faustinus & Jovita
        "02-18" => Some((Class::III, LiturgicalColor::White)),  // St. Simeon
        "02-22" => Some((Class::II, LiturgicalColor::White)),   // Chair of St. Peter at Antioch
        "02-23" => Some((Class::III, LiturgicalColor::Red)),    // St. Peter Damian
        "02-24" => Some((Class::II, LiturgicalColor::Red)),     // St. Matthias, Apostle
        "02-27" => Some((Class::III, LiturgicalColor::White)),  // St. Gabriel of Our Lady of Sorrows
        "02-28" => Some((Class::IV, LiturgicalColor::White)),   // St. Romanus

        // MARCH
        "03-04" => Some((Class::III, LiturgicalColor::White)),  // St. Casimir
        "03-06" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Perpetua & Felicity
        "03-07" => Some((Class::III, LiturgicalColor::White)),  // St. Thomas Aquinas
        "03-08" => Some((Class::IV, LiturgicalColor::White)),   // St. John of God
        "03-09" => Some((Class::IV, LiturgicalColor::Red)),     // St. Frances of Rome
        "03-10" => Some((Class::IV, LiturgicalColor::Red)),     // Forty Holy Martyrs
        "03-12" => Some((Class::III, LiturgicalColor::White)),  // St. Gregory the Great
        "03-17" => Some((Class::III, LiturgicalColor::White)),  // St. Patrick
        "03-18" => Some((Class::IV, LiturgicalColor::White)),   // St. Cyril of Jerusalem
        "03-19" => Some((Class::I, LiturgicalColor::White)),    // St. Joseph (Class I in 1962!)
        "03-21" => Some((Class::III, LiturgicalColor::White)),  // St. Benedict (on Mar 21; major feast Jul 11)
        "03-24" => Some((Class::IV, LiturgicalColor::Red)),     // St. Gabriel the Archangel (now Mar 24)
        "03-25" => Some((Class::I, LiturgicalColor::White)),    // Annunciation (Class I)

        // APRIL
        "04-02" => Some((Class::III, LiturgicalColor::White)),  // St. Francis of Paola
        "04-04" => Some((Class::III, LiturgicalColor::White)),  // St. Isidore of Seville
        "04-05" => Some((Class::III, LiturgicalColor::White)),  // St. Vincent Ferrer
        "04-11" => Some((Class::III, LiturgicalColor::White)),  // St. Leo the Great
        "04-13" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Hermenegild
        "04-14" => Some((Class::III, LiturgicalColor::White)),  // St. Justin
        "04-17" => Some((Class::IV, LiturgicalColor::White)),   // St. Anicetus
        "04-21" => Some((Class::III, LiturgicalColor::White)),  // St. Anselm
        "04-22" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Soter and Caius
        "04-23" => Some((Class::III, LiturgicalColor::Red)),    // St. George
        "04-24" => Some((Class::III, LiturgicalColor::White)),  // St. Fidelis of Sigmaringen
        "04-25" => Some((Class::II, LiturgicalColor::Red)),     // St. Mark, Evangelist
        "04-26" => Some((Class::III, LiturgicalColor::White)),  // Sts. Cletus & Marcellinus
        "04-27" => Some((Class::III, LiturgicalColor::White)),  // St. Peter Canisius
        "04-28" => Some((Class::III, LiturgicalColor::Red)),    // St. Paul of the Cross / St. Vitalis
        "04-29" => Some((Class::III, LiturgicalColor::Red)),    // St. Peter of Verona / St. Catherine of Siena
        "04-30" => Some((Class::III, LiturgicalColor::White)),  // St. Catherine of Siena / St. Pius V

        // MAY
        "05-01" => Some((Class::II, LiturgicalColor::White)),   // St. Joseph the Worker (added 1955, retained 1962)
        // 05-02: removed (Sts. Philip & James relocated to 05-11 in 1962 after St. Joseph the Worker placed on 05-01)
        // 05-03: removed (Inventio Sanctae Crucis abolished by 1960 Codex Rubricarum n.103; does not exist in 1962 calendar)
        "05-04" => Some((Class::IV, LiturgicalColor::White)),   // St. Monica
        "05-05" => Some((Class::IV, LiturgicalColor::White)),   // St. Pius V
        "05-06" => Some((Class::IV, LiturgicalColor::Red)),     // St. John Before the Latin Gate
        "05-07" => Some((Class::IV, LiturgicalColor::White)),   // St. Stanislaus
        "05-09" => Some((Class::IV, LiturgicalColor::Red)),     // St. Gregory Nazianzus
        "05-10" => Some((Class::III, LiturgicalColor::Red)),    // Sts. Antoninus (or St. Gordian)
        "05-11" => Some((Class::II, LiturgicalColor::Red)),     // Sts. Philip and James, Apostles (relocated from 05-02 in 1962)
        "05-12" => Some((Class::III, LiturgicalColor::Red)),    // Sts. Nereus & Achilleus / St. Pancras
        "05-13" => Some((Class::III, LiturgicalColor::White)),  // St. Robert Bellarmine
        "05-14" => Some((Class::IV, LiturgicalColor::White)),   // St. Boniface of Tarsus
        "05-15" => Some((Class::III, LiturgicalColor::White)),  // St. John Baptist de la Salle
        "05-16" => Some((Class::III, LiturgicalColor::White)),  // St. Ubald
        "05-17" => Some((Class::IV, LiturgicalColor::White)),   // St. Pascal Baylon
        "05-18" => Some((Class::IV, LiturgicalColor::Red)),     // St. Venantius
        "05-19" => Some((Class::III, LiturgicalColor::White)),  // St. Peter Celestine / St. Ivo
        "05-20" => Some((Class::III, LiturgicalColor::Red)),    // St. Bernardino of Siena
        "05-24" => Some((Class::IV, LiturgicalColor::White)),   // St. Gregory VII / BVM Help of Christians
        "05-25" => Some((Class::III, LiturgicalColor::Red)),    // St. Gregory VII / Pope Urban I
        "05-26" => Some((Class::III, LiturgicalColor::White)),  // St. Philip Neri
        "05-27" => Some((Class::III, LiturgicalColor::White)),  // St. Bede the Venerable
        "05-28" => Some((Class::IV, LiturgicalColor::Red)),     // St. Augustine of Canterbury
        "05-29" => Some((Class::IV, LiturgicalColor::Red)),     // St. Mary Magdalene de Pazzi
        "05-30" => Some((Class::III, LiturgicalColor::Red)),    // St. Ferdinand III / St. Joan of Arc
        "05-31" => Some((Class::II, LiturgicalColor::White)),   // Queenship of Mary (added 1954)

        // JUNE
        "06-01" => Some((Class::III, LiturgicalColor::Red)),    // St. Angela Merici / Octave of Ascension?
        "06-02" => Some((Class::III, LiturgicalColor::Red)),    // Sts. Marcellinus & Peter
        "06-04" => Some((Class::IV, LiturgicalColor::White)),   // St. Francis Caracciolo
        "06-05" => Some((Class::III, LiturgicalColor::Red)),    // St. Boniface
        "06-06" => Some((Class::IV, LiturgicalColor::White)),   // St. Norbert
        "06-09" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Primus & Felicianus
        "06-10" => Some((Class::IV, LiturgicalColor::White)),   // St. Margaret of Scotland
        "06-11" => Some((Class::III, LiturgicalColor::Red)),    // St. Barnabas
        "06-12" => Some((Class::IV, LiturgicalColor::White)),   // St. John of San Facundo
        "06-13" => Some((Class::III, LiturgicalColor::White)),  // St. Anthony of Padua
        "06-14" => Some((Class::IV, LiturgicalColor::Red)),     // St. Basil the Great
        "06-15" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Vitus etc.
        "06-17" => Some((Class::IV, LiturgicalColor::White)),   // St. Gregory Barbarigo
        "06-18" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Mark & Marcellianus
        "06-19" => Some((Class::III, LiturgicalColor::White)),  // St. Juliana Falconieri
        "06-20" => Some((Class::IV, LiturgicalColor::Red)),     // St. Silverius
        "06-21" => Some((Class::III, LiturgicalColor::White)),  // St. Aloysius Gonzaga
        "06-22" => Some((Class::III, LiturgicalColor::Red)),    // St. Paulinus of Nola
        "06-23" => Some((Class::IV, LiturgicalColor::White)),   // Vigil of St. John Baptist
        "06-24" => Some((Class::I, LiturgicalColor::White)),    // Nativity of St. John Baptist (Class I!)
        "06-25" => Some((Class::IV, LiturgicalColor::Red)),     // St. William of Vercelli
        "06-26" => Some((Class::IV, LiturgicalColor::White)),   // Sts. John & Paul
        "06-28" => Some((Class::III, LiturgicalColor::Red)),    // Vigil of Sts. Peter & Paul / St. Irenaeus
        "06-29" => Some((Class::I, LiturgicalColor::Red)),      // Sts. Peter and Paul (Class I!)
        "06-30" => Some((Class::II, LiturgicalColor::Red)),     // Commemoration of St. Paul

        // JULY
        "07-01" => Some((Class::I, LiturgicalColor::Red)),      // Precious Blood of Our Lord (Class I in 1962)
        "07-02" => Some((Class::II, LiturgicalColor::White)),   // Visitation of BVM
        "07-03" => Some((Class::III, LiturgicalColor::Red)),    // St. Leo II / Finding of St. Stephen
        "07-04" => Some((Class::III, LiturgicalColor::White)),  // St. Peter of Alcantara
        "07-05" => Some((Class::III, LiturgicalColor::Red)),    // St. Anthony Zaccaria
        "07-07" => Some((Class::IV, LiturgicalColor::White)),   // Sts. Cyril & Methodius
        "07-08" => Some((Class::IV, LiturgicalColor::White)),   // St. Elizabeth of Portugal
        "07-10" => Some((Class::IV, LiturgicalColor::Red)),     // Seven Holy Brothers
        "07-11" => Some((Class::II, LiturgicalColor::White)),   // St. Benedict (Major feast—Class II in 1962)
        "07-12" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Nabor & Felix
        "07-13" => Some((Class::III, LiturgicalColor::White)),  // St. Anacletus
        "07-14" => Some((Class::III, LiturgicalColor::White)),  // St. Bonaventure
        "07-15" => Some((Class::III, LiturgicalColor::White)),  // St. Henry / St. Vladimir
        "07-16" => Some((Class::III, LiturgicalColor::White)),  // Our Lady of Mount Carmel
        "07-17" => Some((Class::IV, LiturgicalColor::Red)),     // St. Alexis
        "07-18" => Some((Class::IV, LiturgicalColor::White)),   // St. Camillus de Lellis
        "07-19" => Some((Class::III, LiturgicalColor::White)),  // St. Vincent de Paul
        "07-20" => Some((Class::III, LiturgicalColor::Red)),    // St. Jerome Emiliani
        "07-21" => Some((Class::III, LiturgicalColor::White)),  // St. Praxedes / St. Lawrence of Brindisi
        "07-22" => Some((Class::III, LiturgicalColor::White)),  // St. Mary Magdalene
        "07-23" => Some((Class::III, LiturgicalColor::White)),  // St. Apollinaris / St. Liborius
        "07-24" => Some((Class::IV, LiturgicalColor::White)),   // St. Christina
        "07-25" => Some((Class::II, LiturgicalColor::Red)),     // St. James the Greater, Apostle
        "07-26" => Some((Class::II, LiturgicalColor::White)),   // St. Anne (Class II)
        "07-27" => Some((Class::IV, LiturgicalColor::Red)),     // St. Pantaleon
        "07-28" => Some((Class::III, LiturgicalColor::Red)),    // Sts. Nazarius, Celsus, Victor I, Innocent I
        "07-29" => Some((Class::III, LiturgicalColor::White)),  // St. Martha
        "07-30" => Some((Class::IV, LiturgicalColor::White)),   // Sts. Abdon & Sennen
        "07-31" => Some((Class::III, LiturgicalColor::White)),  // St. Ignatius of Loyola

        // AUGUST
        "08-01" => Some((Class::II, LiturgicalColor::Red)),     // St. Peter's Chains / Holy Maccabees
        "08-02" => Some((Class::III, LiturgicalColor::White)),  // St. Alphonsus Liguori
        "08-03" => Some((Class::IV, LiturgicalColor::Red)),     // Finding of St. Stephen
        "08-04" => Some((Class::III, LiturgicalColor::White)),  // St. Dominic
        "08-05" => Some((Class::III, LiturgicalColor::White)),  // Dedication of St. Mary Major
        "08-06" => Some((Class::II, LiturgicalColor::White)),   // Transfiguration (Class II in 1962)
        "08-07" => Some((Class::III, LiturgicalColor::White)),  // St. Cajetan / Sts. Donatus & Companions
        "08-08" => Some((Class::III, LiturgicalColor::White)),  // Sts. Cyriacus etc.
        "08-09" => Some((Class::IV, LiturgicalColor::Red)),     // St. John Vianney / Vigil of St. Lawrence
        "08-10" => Some((Class::II, LiturgicalColor::Red)),     // St. Lawrence (Class II!)
        "08-11" => Some((Class::III, LiturgicalColor::Red)),    // Sts. Tiburtius & Susanna
        "08-12" => Some((Class::IV, LiturgicalColor::White)),   // St. Clare of Assisi
        "08-13" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Hippolytus & Cassian
        "08-14" => Some((Class::III, LiturgicalColor::White)),  // Vigil of Assumption / St. Eusebius
        "08-15" => Some((Class::I, LiturgicalColor::White)),    // Assumption of BVM (Class I!)
        "08-16" => Some((Class::III, LiturgicalColor::White)),  // St. Joachim (father of BVM)
        "08-17" => Some((Class::IV, LiturgicalColor::White)),   // St. Hyacinth
        "08-18" => Some((Class::IV, LiturgicalColor::White)),   // St. Agapitus
        "08-19" => Some((Class::III, LiturgicalColor::White)),  // St. John Eudes
        "08-20" => Some((Class::III, LiturgicalColor::White)),  // St. Bernard
        "08-21" => Some((Class::III, LiturgicalColor::White)),  // St. Jane Frances de Chantal
        "08-22" => Some((Class::II, LiturgicalColor::White)),   // Immaculate Heart of Mary (Class II in 1962)
        "08-23" => Some((Class::III, LiturgicalColor::White)),  // St. Philip Benizi
        "08-24" => Some((Class::II, LiturgicalColor::Red)),     // St. Bartholomew, Apostle
        "08-25" => Some((Class::III, LiturgicalColor::White)),  // St. Louis of France
        "08-26" => Some((Class::IV, LiturgicalColor::White)),   // St. Zephyrinus
        "08-27" => Some((Class::III, LiturgicalColor::White)),  // St. Joseph Calasanz
        "08-28" => Some((Class::III, LiturgicalColor::White)),  // St. Augustine
        "08-29" => Some((Class::III, LiturgicalColor::Red)),    // Beheading of St. John Baptist
        "08-30" => Some((Class::IV, LiturgicalColor::White)),   // St. Rose of Lima / Sts. Felix & Adauctus
        "08-31" => Some((Class::IV, LiturgicalColor::White)),   // St. Raymond Nonnatus

        // SEPTEMBER
        "09-01" => Some((Class::IV, LiturgicalColor::White)),   // St. Giles
        "09-02" => Some((Class::IV, LiturgicalColor::White)),   // St. Stephen, King of Hungary
        "09-03" => Some((Class::III, LiturgicalColor::White)),  // St. Pius X
        "09-05" => Some((Class::IV, LiturgicalColor::White)),   // St. Lawrence Justinian
        "09-08" => Some((Class::II, LiturgicalColor::White)),   // Nativity of BVM (Class II)
        "09-09" => Some((Class::III, LiturgicalColor::White)),  // St. Peter Claver / St. Gorgonius
        "09-10" => Some((Class::IV, LiturgicalColor::Red)),     // St. Nicholas of Tolentino
        "09-11" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Protus & Hyacinth
        "09-12" => Some((Class::II, LiturgicalColor::White)),   // Most Holy Name of Mary (Class II)
        "09-14" => Some((Class::II, LiturgicalColor::Red)),     // Exaltation of the Holy Cross (Class II)
        "09-15" => Some((Class::II, LiturgicalColor::White)),   // Seven Sorrows of BVM (Class II)
        "09-16" => Some((Class::III, LiturgicalColor::Red)),    // Sts. Cornelius & Cyprian
        "09-17" => Some((Class::III, LiturgicalColor::White)),  // Stigmata of St. Francis / St. Lambert
        "09-18" => Some((Class::IV, LiturgicalColor::White)),   // St. Joseph of Cupertino
        "09-19" => Some((Class::IV, LiturgicalColor::Red)),     // St. Januarius
        "09-20" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Eustace & Companions
        "09-21" => Some((Class::II, LiturgicalColor::Red)),     // St. Matthew, Apostle and Evangelist
        "09-22" => Some((Class::IV, LiturgicalColor::Red)),     // St. Thomas of Villanova
        "09-23" => Some((Class::IV, LiturgicalColor::Red)),     // St. Linus
        "09-24" => Some((Class::III, LiturgicalColor::White)),  // Our Lady of Ransom / St. Gertrude
        "09-26" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Cosmas & Damian
        "09-27" => Some((Class::III, LiturgicalColor::White)),  // St. Vincent de Paul
        "09-28" => Some((Class::IV, LiturgicalColor::White)),   // St. Wenceslaus / St. Lioba
        "09-29" => Some((Class::II, LiturgicalColor::White)),   // St. Michael the Archangel (Class II in 1962)
        "09-30" => Some((Class::III, LiturgicalColor::White)),  // St. Jerome

        // OCTOBER
        "10-01" => Some((Class::III, LiturgicalColor::White)),  // St. Remigius (St. Thérèse is 10-03 in 1962, not 10-01)
        "10-02" => Some((Class::III, LiturgicalColor::White)),  // Holy Guardian Angels
        "10-03" => Some((Class::III, LiturgicalColor::White)),  // St. Thérèse of the Child Jesus (Class III — canonized 1925; Oct 1 is Novus Ordo only)
        "10-04" => Some((Class::III, LiturgicalColor::White)),  // St. Francis of Assisi
        "10-05" => Some((Class::IV, LiturgicalColor::White)),   // St. Placidus etc.
        "10-06" => Some((Class::III, LiturgicalColor::White)),  // St. Bruno
        "10-07" => Some((Class::II, LiturgicalColor::White)),   // Most Holy Rosary (Class II in 1962)
        "10-08" => Some((Class::IV, LiturgicalColor::White)),   // St. Bridget of Sweden
        "10-09" => Some((Class::III, LiturgicalColor::Red)),    // Sts. Denis etc. / St. John Leonard
        "10-10" => Some((Class::IV, LiturgicalColor::White)),   // St. Francis Borgia
        "10-11" => Some((Class::II, LiturgicalColor::White)),   // Maternity of BVM (added 1931, Class II)
        "10-13" => Some((Class::IV, LiturgicalColor::White)),   // St. Edward the Confessor
        "10-14" => Some((Class::III, LiturgicalColor::Red)),    // St. Callistus I
        "10-15" => Some((Class::III, LiturgicalColor::White)),  // St. Teresa of Avila
        "10-16" => Some((Class::III, LiturgicalColor::White)),  // St. Hedwig / St. Margaret Mary
        "10-17" => Some((Class::IV, LiturgicalColor::Red)),     // St. Margaret Mary Alacoque
        "10-18" => Some((Class::II, LiturgicalColor::Red)),     // St. Luke, Evangelist
        "10-19" => Some((Class::IV, LiturgicalColor::Red)),     // St. Peter of Alcantara / St. Paul of the Cross
        "10-20" => Some((Class::IV, LiturgicalColor::White)),   // St. John Cantius
        "10-21" => Some((Class::IV, LiturgicalColor::Red)),     // St. Hilarion
        "10-22" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Philip & Companions
        "10-23" => Some((Class::IV, LiturgicalColor::White)),   // St. Anthony Mary Claret
        "10-24" => Some((Class::IV, LiturgicalColor::White)),   // St. Raphael the Archangel (Class II but moved to Sep 29 in 1960)
        "10-25" => Some((Class::IV, LiturgicalColor::Red)),     // Sts. Chrysanthus & Daria
        "10-26" => Some((Class::IV, LiturgicalColor::White)),   // St. Evaristus
        "10-27" => Some((Class::IV, LiturgicalColor::White)),   // Vigil of Sts. Simon & Jude
        "10-28" => Some((Class::II, LiturgicalColor::Red)),     // Sts. Simon & Jude, Apostles (Class II)

        // NOVEMBER
        "11-01" => Some((Class::I, LiturgicalColor::White)),    // All Saints (Class I!)
        "11-02" => Some((Class::I, LiturgicalColor::Black)),    // All Souls (Class I, privileged)
        "11-04" => Some((Class::III, LiturgicalColor::White)),  // St. Charles Borromeo
        "11-08" => Some((Class::IV, LiturgicalColor::White)),   // Four Crowned Martyrs
        "11-09" => Some((Class::II, LiturgicalColor::White)),   // Dedication of Lateran Basilica (Class II)
        "11-10" => Some((Class::IV, LiturgicalColor::White)),   // St. Andrew Avellino / St. Tryphon
        "11-11" => Some((Class::III, LiturgicalColor::White)),  // St. Martin of Tours
        "11-12" => Some((Class::III, LiturgicalColor::Red)),    // St. Martin I
        "11-13" => Some((Class::IV, LiturgicalColor::White)),   // St. Didacus
        "11-14" => Some((Class::IV, LiturgicalColor::White)),   // St. Josaphat
        "11-15" => Some((Class::III, LiturgicalColor::White)),  // St. Albert the Great
        "11-16" => Some((Class::III, LiturgicalColor::White)),  // St. Gertrude the Great
        "11-17" => Some((Class::IV, LiturgicalColor::White)),   // St. Gregory the Wonderworker
        "11-18" => Some((Class::III, LiturgicalColor::White)),  // Dedication of Basilicas of Ss. Peter & Paul
        "11-19" => Some((Class::III, LiturgicalColor::White)),  // St. Elizabeth of Hungary
        "11-20" => Some((Class::IV, LiturgicalColor::Red)),     // St. Felix of Valois
        "11-21" => Some((Class::II, LiturgicalColor::White)),   // Presentation of BVM (Class II)
        "11-22" => Some((Class::III, LiturgicalColor::Red)),    // St. Cecilia
        "11-23" => Some((Class::III, LiturgicalColor::Red)),    // St. Clement I / St. Felicitas
        "11-24" => Some((Class::III, LiturgicalColor::Red)),    // St. John of the Cross / St. Chrysogonus
        "11-25" => Some((Class::III, LiturgicalColor::Red)),    // St. Catherine of Alexandria
        "11-26" => Some((Class::IV, LiturgicalColor::Red)),     // St. Sylvester, Abbot
        "11-29" => Some((Class::IV, LiturgicalColor::White)),   // Vigil of St. Andrew
        "11-30" => Some((Class::II, LiturgicalColor::Red)),     // St. Andrew, Apostle (Class II)

        // DECEMBER
        "12-02" => Some((Class::IV, LiturgicalColor::Red)),     // St. Bibiana
        "12-03" => Some((Class::III, LiturgicalColor::White)),  // St. Francis Xavier
        "12-04" => Some((Class::III, LiturgicalColor::White)),  // St. Peter Chrysologus / St. Barbara
        "12-05" => Some((Class::IV, LiturgicalColor::White)),   // St. Sabbas
        "12-06" => Some((Class::III, LiturgicalColor::White)),  // St. Nicholas
        "12-07" => Some((Class::III, LiturgicalColor::White)),  // St. Ambrose
        "12-08" => Some((Class::I, LiturgicalColor::White)),    // Immaculate Conception (Class I!)
        "12-10" => Some((Class::III, LiturgicalColor::White)),  // Translation of House of Loreto
        "12-11" => Some((Class::IV, LiturgicalColor::White)),   // St. Damasus I
        "12-13" => Some((Class::III, LiturgicalColor::Red)),    // St. Lucy
        "12-16" => Some((Class::IV, LiturgicalColor::White)),   // St. Eusebius of Vercelli
        "12-21" => Some((Class::II, LiturgicalColor::Red)),     // St. Thomas, Apostle
        "12-24" => Some((Class::I, LiturgicalColor::Purple)),   // Christmas Vigil (Class I — whole day is vigil)
        "12-25" => Some((Class::I, LiturgicalColor::White)),    // Christmas (Class I!)
        "12-26" => Some((Class::II, LiturgicalColor::Red)),     // St. Stephen, Proto-martyr (Class II)
        "12-27" => Some((Class::II, LiturgicalColor::White)),   // St. John, Apostle & Evangelist (Class II)
        "12-28" => Some((Class::II, LiturgicalColor::Red)),     // Holy Innocents (Class II)
        "12-29" => Some((Class::III, LiturgicalColor::Red)),    // St. Thomas Becket
        "12-30" => Some((Class::IV, LiturgicalColor::White)),   // St. Sabinus
        "12-31" => Some((Class::III, LiturgicalColor::White)),  // St. Sylvester I

        _ => None,
    }
}

/// Get the sanctoral feast for a given calendar date.
/// Returns None if there is no sanctoral feast on this day.
pub fn get_sanctoral(date: chrono::NaiveDate, data_root: Option<&Path>) -> Option<SanctoralFeast> {
    let month = date.month();
    let day = date.day();
    let key = format!("{:02}-{:02}", month, day);

    let (class, color) = sanctoral_rank_1962(&key)?;

    // Try to get the feast name from DO data
    let name = if let Some(root) = data_root {
        let sancti_path: PathBuf = root
            .join("web/www/missa/English/Sancti")
            .join(format!("{}.txt", key));
        if sancti_path.exists() {
            parse_do_sancti_file(&sancti_path)
                .map(|(n, _)| n)
                .unwrap_or_else(|| fallback_name(&key))
        } else {
            fallback_name(&key)
        }
    } else {
        fallback_name(&key)
    };

    Some(SanctoralFeast {
        name,
        class,
        color,
        do_key: key,
    })
}

fn fallback_name(key: &str) -> String {
    format!("Feast ({})", key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_major_feasts_have_ranks() {
        // Class I feasts
        assert_eq!(sanctoral_rank_1962("01-01").unwrap().0, Class::II);  // Circumcision
        assert_eq!(sanctoral_rank_1962("03-19").unwrap().0, Class::I);   // St. Joseph
        assert_eq!(sanctoral_rank_1962("03-25").unwrap().0, Class::I);   // Annunciation
        assert_eq!(sanctoral_rank_1962("06-24").unwrap().0, Class::I);   // St. John Baptist
        assert_eq!(sanctoral_rank_1962("06-29").unwrap().0, Class::I);   // Sts. Peter & Paul
        assert_eq!(sanctoral_rank_1962("08-15").unwrap().0, Class::I);   // Assumption
        assert_eq!(sanctoral_rank_1962("11-01").unwrap().0, Class::I);   // All Saints
        assert_eq!(sanctoral_rank_1962("12-08").unwrap().0, Class::I);   // Immaculate Conception
        assert_eq!(sanctoral_rank_1962("12-25").unwrap().0, Class::I);   // Christmas
    }
}
