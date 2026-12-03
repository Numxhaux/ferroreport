//! English regions: the number and date data Java 21.0.13 has for each English locale whose
//! formats differ from en_US's. Generated with the JDK (`DecimalFormatSymbols`,
//! `DateFormatSymbols`, `DateFormat.getDateTimeInstance(SHORT, SHORT)`,
//! `DateTimeFormatter.ofLocalizedTime(FormatStyle.LONG)`, `Calendar.getFirstDayOfWeek()`) for
//! every `en_` locale Java has; the regions with the same data share one locale. Tags Java has
//! no English data for (`en_FR`, `en_XX`) are written with en_US's, as in Java.

use super::locale::{Locale, EN_SHORT_MONTHS, EN_US};

const SEPT_SHORT_MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec"];
const AU_SHORT_MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "June", "July", "Aug", "Sept", "Oct", "Nov", "Dec"];

/// en_GB, and en_150, en_AI, en_CC, en_CK, en_CM, en_CX, en_DG, en_FK, en_GG, en_GI, en_IM, en_IO,
/// en_JE, en_MG, en_MS, en_MU, en_NF, en_NG, en_NR, en_NU, en_PN, en_RW, en_SC, en_SH, en_SX,
/// en_TK, en_TV, en_TZ, en_UG: `Sept` for short month names, `am`/`pm`, `dd/MM/y, HH:mm` for the
/// short date and time, weeks starting on Monday.
pub const EN_GB: Locale =
    Locale { tag: "en_GB", currency_symbol: "\u{A3}", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_001, and en_BB, en_BM, en_CY, en_ER, en_FJ, en_FM, en_GD, en_GH, en_GM, en_GY, en_KI, en_KN,
/// en_KY, en_LC, en_LR, en_LS, en_MW, en_MY, en_NA, en_PG, en_PW, en_SB, en_SL, en_SS, en_SZ,
/// en_TC, en_TO, en_VC, en_VG, en_VU, en_ZM: `Sept` for short month names, `am`/`pm`, `dd/MM/y,
/// h:mm a` for the short date and time, weeks starting on Monday.
pub(crate) const EN_001: Locale =
    Locale { tag: "en_001", currency_symbol: "\u{A4}", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_AE: `dd/MM/y, h:mm a` for the short date and time, weeks starting on Saturday.
pub(crate) const EN_AE: Locale = Locale { tag: "en_AE", currency_symbol: "AED", ..EN_US };

/// en_AG, and en_BS, en_DM, en_JM, en_MO, en_PK, en_TT, en_WS: `Sept` for short month names,
/// `am`/`pm`, `dd/MM/y, h:mm a` for the short date and time, weeks starting on Sunday.
pub(crate) const EN_AG: Locale =
    Locale { tag: "en_AG", currency_symbol: "$", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_AU: `June`, `July`, `Sept` for short month names, `am`/`pm`, `d/M/yy, h:mm a` for the short
/// date and time, weeks starting on Monday.
pub(crate) const EN_AU: Locale =
    Locale { tag: "en_AU", currency_symbol: "$", short_months: AU_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_BE: a comma for decimals and a point between groups, `Sept` for short month names, `am`/`pm`,
/// `dd/MM/yy, HH:mm` for the short date and time, weeks starting on Monday.
pub(crate) const EN_BE: Locale = Locale {
    tag: "en_BE",
    decimal_separator: ',',
    grouping_separator: '.',
    currency_symbol: "\u{20AC}",
    short_months: SEPT_SHORT_MONTHS,
    am_pm: ["am", "pm"],
    ..EN_US
};

/// en_BI: `M/d/yy, HH:mm` for the short date and time, weeks starting on Monday.
pub(crate) const EN_BI: Locale = Locale { tag: "en_BI", currency_symbol: "FBu", ..EN_US };

/// en_BW, and en_BZ: `Sept` for short month names, `am`/`pm`, `dd/MM/yy, HH:mm` for the short date
/// and time, weeks starting on Sunday.
pub(crate) const EN_BW: Locale =
    Locale { tag: "en_BW", currency_symbol: "P", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_CA: `a.m.`/`p.m.`, `y-MM-dd, h:mm a` for the short date and time, weeks starting on Sunday.
pub(crate) const EN_CA: Locale = Locale { tag: "en_CA", currency_symbol: "$", am_pm: ["a.m.", "p.m."], ..EN_US };

/// en_CH: a point for decimals and a right single quote (U+2019) between groups, `Sept` for short
/// month names, `am`/`pm`, `dd.MM.y, HH:mm` for the short date and time, weeks starting on Monday.
pub(crate) const EN_CH: Locale = Locale {
    tag: "en_CH",
    grouping_separator: '\u{2019}',
    currency_symbol: "CHF",
    short_months: SEPT_SHORT_MONTHS,
    am_pm: ["am", "pm"],
    ..EN_US
};

/// en_DE, and en_AT, en_NL: a comma for decimals and a point between groups, `Sept` for short month
/// names, `am`/`pm`, `dd/MM/y, HH:mm` for the short date and time, weeks starting on Monday.
pub(crate) const EN_DE: Locale = Locale {
    tag: "en_DE",
    decimal_separator: ',',
    grouping_separator: '.',
    currency_symbol: "\u{20AC}",
    short_months: SEPT_SHORT_MONTHS,
    am_pm: ["am", "pm"],
    ..EN_US
};

/// en_DK: a comma for decimals and a point between groups, `Sept` for short month names, `am`/`pm`,
/// `dd/MM/y, HH.mm` for the short date and time, weeks starting on Monday.
pub(crate) const EN_DK: Locale = Locale {
    tag: "en_DK",
    decimal_separator: ',',
    grouping_separator: '.',
    currency_symbol: "kr.",
    short_months: SEPT_SHORT_MONTHS,
    am_pm: ["am", "pm"],
    ..EN_US
};

/// en_FI: a comma for decimals and a no-break space between groups, `Sept` for short month names,
/// `am`/`pm`, `dd/MM/y, H.mm` for the short date and time, weeks starting on Monday.
pub(crate) const EN_FI: Locale = Locale {
    tag: "en_FI",
    decimal_separator: ',',
    grouping_separator: '\u{A0}',
    currency_symbol: "\u{20AC}",
    short_months: SEPT_SHORT_MONTHS,
    am_pm: ["am", "pm"],
    ..EN_US
};

/// en_HK: `Sept` for short month names, `am`/`pm`, `d/M/y, h:mm a` for the short date and time,
/// weeks starting on Sunday.
pub(crate) const EN_HK: Locale =
    Locale { tag: "en_HK", currency_symbol: "HK$", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_IE: `Sept` for short month names, `a.m.`/`p.m.`, `dd/MM/y, HH:mm` for the short date and
/// time, weeks starting on Monday.
pub(crate) const EN_IE: Locale =
    Locale { tag: "en_IE", currency_symbol: "\u{20AC}", short_months: SEPT_SHORT_MONTHS, am_pm: ["a.m.", "p.m."], ..EN_US };

/// en_IL: `Sept` for short month names, `am`/`pm`, `dd/MM/y, H:mm` for the short date and time,
/// weeks starting on Sunday.
pub(crate) const EN_IL: Locale =
    Locale { tag: "en_IL", currency_symbol: "\u{20AA}", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_IN: `Sept` for short month names, `am`/`pm`, `dd/MM/yy, h:mm a` for the short date and time,
/// weeks starting on Sunday.
pub(crate) const EN_IN: Locale =
    Locale { tag: "en_IN", currency_symbol: "\u{20B9}", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_KE, and en_MT: `Sept` for short month names, `am`/`pm`, `dd/MM/y, HH:mm` for the short date
/// and time, weeks starting on Sunday.
pub(crate) const EN_KE: Locale =
    Locale { tag: "en_KE", currency_symbol: "Ksh", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_MP: weeks starting on Monday.
pub(crate) const EN_MP: Locale = Locale { tag: "en_MP", currency_symbol: "$", ..EN_US };

/// en_MV: `Sept` for short month names, `am`/`pm`, `d-M-yy HH:mm` for the short date and time,
/// weeks starting on Friday.
pub(crate) const EN_MV: Locale =
    Locale { tag: "en_MV", currency_symbol: "Rf", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_NZ: `Sept` for short month names, `am`/`pm`, `d/MM/yy, h:mm a` for the short date and time,
/// weeks starting on Monday.
pub(crate) const EN_NZ: Locale =
    Locale { tag: "en_NZ", currency_symbol: "$", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_SD: `Sept` for short month names, `am`/`pm`, `dd/MM/y, h:mm a` for the short date and time,
/// weeks starting on Saturday.
pub(crate) const EN_SD: Locale =
    Locale { tag: "en_SD", currency_symbol: "SDG", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_SE: a comma for decimals and a no-break space between groups, `Sept` for short month names,
/// `am`/`pm`, `y-MM-dd, HH:mm` for the short date and time, weeks starting on Monday.
pub(crate) const EN_SE: Locale = Locale {
    tag: "en_SE",
    decimal_separator: ',',
    grouping_separator: '\u{A0}',
    currency_symbol: "kr",
    short_months: SEPT_SHORT_MONTHS,
    am_pm: ["am", "pm"],
    ..EN_US
};

/// en_SG: `Sept` for short month names, `am`/`pm`, `d/M/yy, h:mm a` for the short date and time,
/// weeks starting on Sunday.
pub(crate) const EN_SG: Locale =
    Locale { tag: "en_SG", currency_symbol: "$", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// en_SI: a comma for decimals and a point between groups, `Sept` for short month names, `am`/`pm`,
/// `dd/MM/y, HH:mm` for the short date and time, weeks starting on Monday.
pub(crate) const EN_SI: Locale = Locale {
    tag: "en_SI",
    decimal_separator: ',',
    grouping_separator: '.',
    currency_symbol: "\u{20AC}",
    short_months: SEPT_SHORT_MONTHS,
    am_pm: ["am", "pm"],
    ..EN_US
};

/// en_ZA: a comma for decimals and a no-break space between groups, `Sept` for short month names,
/// `am`/`pm`, `y/MM/dd, HH:mm` for the short date and time, weeks starting on Sunday.
pub(crate) const EN_ZA: Locale = Locale {
    tag: "en_ZA",
    decimal_separator: ',',
    grouping_separator: '\u{A0}',
    currency_symbol: "R",
    short_months: SEPT_SHORT_MONTHS,
    am_pm: ["am", "pm"],
    ..EN_US
};

/// en_ZW: `Sept` for short month names, `am`/`pm`, `d/M/y, HH:mm` for the short date and time,
/// weeks starting on Sunday.
pub(crate) const EN_ZW: Locale =
    Locale { tag: "en_ZW", currency_symbol: "ZWG", short_months: SEPT_SHORT_MONTHS, am_pm: ["am", "pm"], ..EN_US };

/// The locale that formats `en_{country}`, for the regions whose data in Java is not en_US's.
pub(crate) fn locale(country: &str) -> Option<&'static Locale> {
    Some(match country {
        "150" | "AI" | "CC" | "CK" | "CM" | "CX" | "DG" | "FK" | "GB" | "GG" | "GI" | "IM" | "IO" | "JE" | "MG" | "MS" | "MU"
        | "NF" | "NG" | "NR" | "NU" | "PN" | "RW" | "SC" | "SH" | "SX" | "TK" | "TV" | "TZ" | "UG" => &EN_GB,
        "001" | "BB" | "BM" | "CY" | "ER" | "FJ" | "FM" | "GD" | "GH" | "GM" | "GY" | "KI" | "KN" | "KY" | "LC" | "LR" | "LS"
        | "MW" | "MY" | "NA" | "PG" | "PW" | "SB" | "SL" | "SS" | "SZ" | "TC" | "TO" | "VC" | "VG" | "VU" | "ZM" => &EN_001,
        "AE" => &EN_AE,
        "AG" | "BS" | "DM" | "JM" | "MO" | "PK" | "TT" | "WS" => &EN_AG,
        "AU" => &EN_AU,
        "BE" => &EN_BE,
        "BI" => &EN_BI,
        "BW" | "BZ" => &EN_BW,
        "CA" => &EN_CA,
        "CH" => &EN_CH,
        "AT" | "DE" | "NL" => &EN_DE,
        "DK" => &EN_DK,
        "FI" => &EN_FI,
        "HK" => &EN_HK,
        "IE" => &EN_IE,
        "IL" => &EN_IL,
        "IN" => &EN_IN,
        "KE" | "MT" => &EN_KE,
        "MP" => &EN_MP,
        "MV" => &EN_MV,
        "NZ" => &EN_NZ,
        "SD" => &EN_SD,
        "SE" => &EN_SE,
        "SG" => &EN_SG,
        "SI" => &EN_SI,
        "ZA" => &EN_ZA,
        "ZW" => &EN_ZW,
        _ => return None,
    })
}

/// What a locale of this module has besides its symbols and names.
pub(crate) struct Formats {
    /// `DateFormat.getDateTimeInstance(SHORT, SHORT)`: a date without a pattern.
    pub short_date_time: &'static str,
    /// `DateTimeFormatter.ofLocalizedTime(FormatStyle.LONG)`: `TIME()` without a pattern.
    pub time: &'static str,
    /// `Calendar.getFirstDayOfWeek()`, 0 for Sunday: `DATERANGE("WEEK")`.
    pub first_day_of_week: u32,
    /// The month names of `LLL` and a lone `MMM`.
    pub standalone_short_months: [&'static str; 12],
}

/// The formats of the locale tagged `tag`, if it is one of this module's.
pub(crate) fn formats(tag: &str) -> Option<&'static Formats> {
    if !tag.starts_with("en_") {
        return None;
    }
    FORMATS.iter().find(|f| f.0 == tag).map(|f| &f.1)
}

const FORMATS: &[(&str, Formats)] = &[
    (
        "en_GB",
        Formats {
            short_date_time: "dd/MM/y, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_001",
        Formats {
            short_date_time: "dd/MM/y, h:mm\u{202F}a",
            time: "h:mm:ss\u{202F}a z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_AE",
        Formats {
            short_date_time: "dd/MM/y, h:mm\u{202F}a",
            time: "h:mm:ss\u{202F}a z",
            first_day_of_week: 6,
            standalone_short_months: EN_SHORT_MONTHS,
        },
    ),
    (
        "en_AG",
        Formats {
            short_date_time: "dd/MM/y, h:mm\u{202F}a",
            time: "h:mm:ss\u{202F}a z",
            first_day_of_week: 0,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_AU",
        Formats {
            short_date_time: "d/M/yy, h:mm\u{202F}a",
            time: "h:mm:ss\u{202F}a z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_BE",
        Formats {
            short_date_time: "dd/MM/yy, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_BI",
        Formats {
            short_date_time: "M/d/yy, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 1,
            standalone_short_months: EN_SHORT_MONTHS,
        },
    ),
    (
        "en_BW",
        Formats {
            short_date_time: "dd/MM/yy, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 0,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_CA",
        Formats {
            short_date_time: "y-MM-dd, h:mm\u{202F}a",
            time: "h:mm:ss\u{202F}a z",
            first_day_of_week: 0,
            standalone_short_months: EN_SHORT_MONTHS,
        },
    ),
    (
        "en_CH",
        Formats {
            short_date_time: "dd.MM.y, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_DE",
        Formats {
            short_date_time: "dd/MM/y, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_DK",
        Formats {
            short_date_time: "dd/MM/y, HH.mm",
            time: "HH.mm.ss z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_FI",
        Formats {
            short_date_time: "dd/MM/y, H.mm",
            time: "H.mm.ss z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_HK",
        Formats {
            short_date_time: "d/M/y, h:mm\u{202F}a",
            time: "h:mm:ss\u{202F}a z",
            first_day_of_week: 0,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_IE",
        Formats {
            short_date_time: "dd/MM/y, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_IL",
        Formats {
            short_date_time: "dd/MM/y, H:mm",
            time: "H:mm:ss z",
            first_day_of_week: 0,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_IN",
        Formats {
            short_date_time: "dd/MM/yy, h:mm\u{202F}a",
            time: "h:mm:ss\u{202F}a z",
            first_day_of_week: 0,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_KE",
        Formats {
            short_date_time: "dd/MM/y, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 0,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_MP",
        Formats {
            short_date_time: "M/d/yy, h:mm\u{202F}a",
            time: "h:mm:ss\u{202F}a z",
            first_day_of_week: 1,
            standalone_short_months: EN_SHORT_MONTHS,
        },
    ),
    (
        "en_MV",
        Formats {
            short_date_time: "d-M-yy HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 5,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_NZ",
        Formats {
            short_date_time: "d/MM/yy, h:mm\u{202F}a",
            time: "h:mm:ss\u{202F}a z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_SD",
        Formats {
            short_date_time: "dd/MM/y, h:mm\u{202F}a",
            time: "h:mm:ss\u{202F}a z",
            first_day_of_week: 6,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_SE",
        Formats {
            short_date_time: "y-MM-dd, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_SG",
        Formats {
            short_date_time: "d/M/yy, h:mm\u{202F}a",
            time: "h:mm:ss\u{202F}a z",
            first_day_of_week: 0,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_SI",
        Formats {
            short_date_time: "dd/MM/y, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 1,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_ZA",
        Formats {
            short_date_time: "y/MM/dd, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 0,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
    (
        "en_ZW",
        Formats {
            short_date_time: "d/M/y, HH:mm",
            time: "HH:mm:ss z",
            first_day_of_week: 0,
            standalone_short_months: SEPT_SHORT_MONTHS,
        },
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Each of these locales' currency sign is the one Java gives its own tag.
    #[test]
    fn currency_signs_are_javas() {
        for (tag, _) in FORMATS {
            let locale = locale(&tag[3..]).unwrap();
            assert_eq!(locale.tag, *tag);
            assert_eq!(super::super::currency::symbol("en", &tag[3..]), locale.currency_symbol, "{tag}");
        }
    }
}
