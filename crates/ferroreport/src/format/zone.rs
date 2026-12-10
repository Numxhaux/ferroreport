//! The report's time zone (`REPORT_TIME_ZONE`): the offset and the names `z`, `zzzz`, `Z` and
//! `X` write, and the wall time of an instant (`new Date()`, milliseconds since 1970).
//!
//! A date in ferroreport is a date and time on the report's clock, as a JasperReports report
//! filled on a machine set to its time zone sees the dates of its rows. UTC, the default, is the
//! clock every report had before time zones: nothing about it changes.

use super::locale::Locale;
use super::zone_names as names;
use chrono::{Duration, LocalResult, NaiveDateTime, Offset, TimeZone as _};
use chrono_tz::{OffsetComponents, Tz};
use std::cell::Cell;

/// A time zone as `java.util.TimeZone.getTimeZone` reads an ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeZone(Kind);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// `UTC`: what ferroreport has always written.
    Utc,
    /// A zone of the tz database (`America/Santo_Domingo`), with the index of the ID Java names
    /// it by in its table of names.
    Named { rules: Tz, names: Option<u16> },
    /// A fixed offset in seconds: Java's custom IDs (`GMT-04:00`) and `EST`, `MST`, `HST`. `names`
    /// as in `Named`; a custom ID has none.
    Fixed { seconds: i32, names: Option<u16> },
}

thread_local! {
    static CURRENT: Cell<TimeZone> = const { Cell::new(TimeZone::UTC) };
}

/// The time zone of the report being filled on this thread (UTC outside a fill).
pub fn current() -> TimeZone {
    CURRENT.with(Cell::get)
}

/// Makes `zone` the report's time zone until the guard is dropped.
pub(crate) fn enter(zone: TimeZone) -> ZoneGuard {
    ZoneGuard(CURRENT.with(|c| c.replace(zone)))
}

/// Puts the time zone back as it was when dropped.
pub(crate) struct ZoneGuard(TimeZone);

impl Drop for ZoneGuard {
    fn drop(&mut self) {
        CURRENT.with(|c| c.set(self.0));
    }
}

impl TimeZone {
    /// UTC, the default.
    pub const UTC: TimeZone = TimeZone(Kind::Utc);

    /// Reads a time zone ID as `TimeZone.getTimeZone` does: a tz database name
    /// (`America/Santo_Domingo`, `Europe/Madrid`, `UTC`), one of Java's three-letter IDs (`PST`,
    /// `EST`) or a custom offset (`GMT-04:00`, `GMT+5:30`, `GMT+0530`). `None` for any other text,
    /// which Java would take as GMT without a word.
    pub fn parse(id: &str) -> Option<TimeZone> {
        if id == "UTC" {
            return Some(TimeZone::UTC);
        }
        let index = names::ZONES.binary_search(&id).ok().map(|i| i as u16);
        match names::ALIASES.iter().find(|(alias, _)| *alias == id) {
            // `EST`, `MST` and `HST` are fixed offsets (`-05:00`), the others zones.
            Some((_, rules)) => match custom_offset(rules) {
                Some(seconds) => return Some(TimeZone(Kind::Fixed { seconds, names: index })),
                None => return rules.parse::<Tz>().ok().map(|tz| TimeZone(Kind::Named { rules: tz, names: index })),
            },
            None => {
                if let Ok(tz) = id.parse::<Tz>() {
                    return Some(TimeZone(Kind::Named { rules: tz, names: index }));
                }
            }
        }
        custom_offset(id.strip_prefix("GMT")?).map(|seconds| TimeZone(Kind::Fixed { seconds, names: None }))
    }

    /// Like [`TimeZone::parse`], for the value of `REPORT_TIME_ZONE` or the report's
    /// `net.sf.jasperreports.default.timezone`, with the error a report gets for an ID it cannot
    /// read.
    pub(crate) fn from_param(id: &str) -> crate::Result<TimeZone> {
        TimeZone::parse(id.trim()).ok_or_else(|| {
            crate::Error::Data(format!(
                "unknown time zone `{id}` in REPORT_TIME_ZONE: expected a tz database name such as \
                 `America/Santo_Domingo`, or an offset such as `GMT-04:00`"
            ))
        })
    }

    /// The date and time on this zone's clock at the instant `utc`.
    pub fn local(self, utc: NaiveDateTime) -> NaiveDateTime {
        match self.0 {
            Kind::Utc => utc,
            Kind::Named { rules, .. } => rules.from_utc_datetime(&utc).naive_local(),
            Kind::Fixed { seconds, .. } => utc + Duration::seconds(seconds as i64),
        }
    }

    /// The instant (in UTC) of a date and time on this zone's clock, as
    /// `java.util.GregorianCalendar` reads one: a time the clock repeats when it goes back is
    /// read as the later one (standard time), a time it skips as if the clock had not moved yet
    /// (`02:30` the day clocks go forward at 2:00 is `03:30` daylight time).
    pub fn utc(self, local: NaiveDateTime) -> NaiveDateTime {
        match self.0 {
            Kind::Utc => local,
            Kind::Named { rules, .. } => match rules.from_local_datetime(&local) {
                LocalResult::Single(dt) => dt.naive_utc(),
                LocalResult::Ambiguous(a, b) => a.naive_utc().max(b.naive_utc()),
                LocalResult::None => {
                    // The offset of the clock before it moved, a few hours earlier.
                    let before = rules.offset_from_local_datetime(&(local - Duration::hours(6))).earliest();
                    let seconds = before.map(|o| o.fix().local_minus_utc()).unwrap_or(0);
                    local - Duration::seconds(seconds as i64)
                }
            },
            Kind::Fixed { seconds, .. } => local - Duration::seconds(seconds as i64),
        }
    }

    /// The date and time `local` stands for: itself, unless the clock skips it, when it is the
    /// time Java writes for it (an hour later, or the length of the skip).
    pub(crate) fn normalize(self, local: NaiveDateTime) -> NaiveDateTime {
        match self.0 {
            Kind::Named { .. } => self.local(self.utc(local)),
            _ => local,
        }
    }

    /// The offset from UTC in seconds at a date and time on this zone's clock, and whether it
    /// is daylight saving time then.
    pub(crate) fn offset_at(self, local: NaiveDateTime) -> (i32, bool) {
        match self.0 {
            Kind::Utc => (0, false),
            Kind::Named { rules, .. } => {
                let utc = self.utc(local);
                let offset = rules.offset_from_utc_datetime(&utc);
                let dst = offset.dst_offset();
                // A zone whose standard time is its summer time, winter being "daylight" time
                // an hour back (Europe/Dublin in the tz database), is told as Java's data tells
                // it: summer is daylight time.
                let daylight = if dst.is_zero() {
                    (1..12).any(|month| {
                        rules.offset_from_utc_datetime(&(utc + Duration::days(30 * month))).dst_offset() < Duration::zero()
                    })
                } else {
                    dst > Duration::zero()
                };
                (offset.fix().local_minus_utc(), daylight)
            }
            Kind::Fixed { seconds, .. } => (seconds, false),
        }
    }

    /// The name SimpleDateFormat writes for `z` (`long` false) or `zzzz` (`long` true) at
    /// `local`, in `locale`'s language.
    pub(crate) fn name(self, local: NaiveDateTime, long: bool, locale: &Locale) -> String {
        let (seconds, daylight) = self.offset_at(local);
        let index = match self.0 {
            Kind::Utc => return (if long { locale.utc_long_name() } else { "UTC" }).to_string(),
            Kind::Named { names, .. } | Kind::Fixed { names, .. } => names,
        };
        match index {
            Some(zone) => names::text(lookup(locale.tag, zone, daylight as usize * 2 + long as usize)).to_string(),
            // A custom ID, or a zone Java does not know: Java writes the offset.
            None => {
                let minutes = seconds / 60;
                let sign = if minutes < 0 { '-' } else { '+' };
                format!("GMT{sign}{:02}:{:02}", minutes.abs() / 60, minutes.abs() % 60)
            }
        }
    }
}

/// The text of name `slot` (standard short, standard long, daylight short, daylight long) of
/// zone `zone` in the table of the locale with data tag `tag`.
fn lookup(tag: &str, zone: u16, slot: usize) -> u16 {
    let mut table = names::table(tag);
    loop {
        if let Some((_, base)) = names::BASES.iter().find(|(name, _)| *name == table) {
            return base[zone as usize][slot];
        }
        let Some((_, parent, diffs)) = names::OVERRIDES.iter().find(|(name, _, _)| *name == table) else {
            return names::BASES[0].1[zone as usize][slot];
        };
        if let Ok(i) = diffs.binary_search_by_key(&(zone, slot as u8), |&(z, s, _)| (z, s)) {
            return diffs[i].2;
        }
        table = parent;
    }
}

/// The seconds of an offset written after `GMT` in a custom ID (`+5`, `-04:00`, `+0530`), or
/// as Java writes a fixed zone's rules (`-05:00`).
fn custom_offset(text: &str) -> Option<i32> {
    let (sign, rest) = match text.as_bytes().first()? {
        b'+' => (1, &text[1..]),
        b'-' => (-1, &text[1..]),
        _ => return None,
    };
    if !rest.bytes().all(|b| b.is_ascii_digit() || b == b':') {
        return None;
    }
    let (hours, minutes) = match rest.split_once(':') {
        Some((h, m)) if (1..=2).contains(&h.len()) && m.len() == 2 => (h, m),
        None if (1..=2).contains(&rest.len()) => (rest, "0"),
        None if rest.len() == 4 => rest.split_at(2),
        _ => return None,
    };
    let (hours, minutes): (i32, i32) = (hours.parse().ok()?, minutes.parse().ok()?);
    (hours <= 23 && minutes <= 59).then_some(sign * (hours * 3600 + minutes * 60))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(id: &str) -> Option<Kind> {
        TimeZone::parse(id).map(|zone| zone.0)
    }

    #[test]
    fn reads_ids_as_java_does() {
        assert_eq!(TimeZone::parse("UTC"), Some(TimeZone::UTC));
        assert!(matches!(kind("America/Santo_Domingo"), Some(Kind::Named { names: Some(_), .. })));
        assert!(matches!(kind("PST"), Some(Kind::Named { rules: Tz::America__Los_Angeles, .. })));
        assert!(matches!(kind("EST"), Some(Kind::Fixed { seconds: -18000, names: Some(_) })));
        assert_eq!(kind("GMT-04:00"), Some(Kind::Fixed { seconds: -14400, names: None }));
        assert_eq!(kind("GMT+5:30"), Some(Kind::Fixed { seconds: 19800, names: None }));
        assert_eq!(kind("GMT+0545"), Some(Kind::Fixed { seconds: 20700, names: None }));
        assert_eq!(kind("GMT+3"), Some(Kind::Fixed { seconds: 10800, names: None }));
        for bad in ["", "america/santo_domingo", "Mars/Olympus", "GMT+24", "GMT+5:3", "+05:00", "-05:00", "SystemV/AST4"] {
            assert_eq!(TimeZone::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn every_zone_java_knows_has_rules() {
        for id in names::ZONES {
            assert!(TimeZone::parse(id).is_some(), "{id}");
        }
    }
}
