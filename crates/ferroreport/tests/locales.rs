//! A locale without data of its own (`fr_MC`, `pt_AO`, `de_LU`) formats with the closest one
//! but stays the report's locale, as in JasperReports: `REPORT_LOCALE`, the `Locale` getters
//! on it, the resource bundle and the PDF's language go by the tag asked for. The expected
//! texts are what JasperReports 6.20.6 fills on Java 21 with the same template and bundles.

use ferroreport::{Format, Renderer};

const TEMPLATE: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<jasperReport xmlns="http://jasperreports.sourceforge.net/jasperreports" name="locales" pageWidth="595" pageHeight="842" columnWidth="555" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20" resourceBundle="messages" whenNoDataType="AllSectionsNoDetail">
  <title><band height="80">
    <textField><reportElement x="0" y="0" width="555" height="20"/><textFieldExpression><![CDATA[$R{greeting} + "|" + $R{lang} + "|" + $R{base}]]></textFieldExpression></textField>
    <textField><reportElement x="0" y="20" width="555" height="20"/><textFieldExpression><![CDATA[String.valueOf($P{REPORT_LOCALE})]]></textFieldExpression></textField>
    <textField><reportElement x="0" y="40" width="555" height="20"/><textFieldExpression><![CDATA[$P{REPORT_LOCALE}.getDisplayName($P{REPORT_LOCALE}) + "|" + $P{REPORT_LOCALE}.getCountry() + "|" + $P{REPORT_LOCALE}.getDisplayCountry($P{REPORT_LOCALE})]]></textFieldExpression></textField>
    <textField pattern="#,##0.00 ¤"><reportElement x="0" y="60" width="555" height="20"/><textFieldExpression><![CDATA[new java.math.BigDecimal("-1234567.5")]]></textFieldExpression></textField>
  </band></title>
</jasperReport>"##;

/// A renderer for `tag` with the bundles `messages`, `messages_fr`, `messages_fr_FR`,
/// `messages_fr_MC` and `messages_de`.
fn renderer(tag: &str) -> Renderer {
    Renderer::new()
        .locale(tag)
        .resource("messages.properties", b"greeting=Hello\nbase=base\nlang=none\n".to_vec())
        .resource("messages_fr.properties", b"greeting=Bonjour\nlang=fr\n".to_vec())
        .resource("messages_fr_FR.properties", b"greeting=Bonjour France\n".to_vec())
        .resource("messages_fr_MC.properties", b"greeting=Bonjour Monaco\n".to_vec())
        .resource("messages_de.properties", b"greeting=Hallo\nlang=de\n".to_vec())
}

fn lines(renderer: Renderer, params: serde_json::Value) -> Vec<String> {
    template_lines(TEMPLATE, renderer, params)
}

fn template_lines(template: &str, mut renderer: Renderer, params: serde_json::Value) -> Vec<String> {
    let csv = renderer.render_json_as(template, &serde_json::json!([]), &params, Format::Csv).unwrap();
    String::from_utf8(csv).unwrap().lines().map(|l| l.trim_matches('"').to_string()).collect()
}

/// An amount with `¤`, a number, 5 September 2026 14:07:09 with a pattern, without one (the
/// short date and time) and with `h:mm a`, and `TIME(10, 30, 15)` without a pattern.
const FORMATS: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<jasperReport xmlns="http://jasperreports.sourceforge.net/jasperreports" name="formats" pageWidth="595" pageHeight="842" columnWidth="555" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20" whenNoDataType="AllSectionsNoDetail">
  <title><band height="120">
    <textField pattern="#,##0.00 ¤"><reportElement x="0" y="0" width="555" height="20"/><textFieldExpression><![CDATA[new java.math.BigDecimal("-1234567.5")]]></textFieldExpression></textField>
    <textField pattern="#,##0.00"><reportElement x="0" y="20" width="555" height="20"/><textFieldExpression><![CDATA[new java.math.BigDecimal("-1234567.5")]]></textFieldExpression></textField>
    <textField pattern="EEE d MMM yyyy"><reportElement x="0" y="40" width="555" height="20"/><textFieldExpression><![CDATA[new java.util.Date(1788617229000L)]]></textFieldExpression></textField>
    <textField><reportElement x="0" y="60" width="555" height="20"/><textFieldExpression><![CDATA[new java.util.Date(1788617229000L)]]></textFieldExpression></textField>
    <textField pattern="h:mm a"><reportElement x="0" y="80" width="555" height="20"/><textFieldExpression><![CDATA[new java.util.Date(1788617229000L)]]></textFieldExpression></textField>
    <textField><reportElement x="0" y="100" width="555" height="20"/><textFieldExpression><![CDATA[TIME(10, 30, 15)]]></textFieldExpression></textField>
  </band></title>
</jasperReport>"##;

/// Checks `FORMATS` filled for each tag against what JasperReports 6.20.6 fills on Java 21.0.13.
fn assert_formats(cases: &[(&str, [&str; 6])]) {
    let mut wrong = Vec::new();
    for (tag, expected) in cases {
        let got = template_lines(FORMATS, Renderer::new().locale(tag), serde_json::json!({}));
        if got != expected {
            wrong.push(format!("{tag}: JasperReports {expected:?}, ferroreport {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Portuguese tags Java has no data for (`pt_US`, `pt_ES`, `pt_XX`) are written with `pt`'s
/// data, Brazil's; only the regions whose CLDR data is Portugal's take pt_PT's, and Macao its
/// 12-hour clock (#182).
#[test]
fn portuguese_regions_are_javas() {
    assert_formats(&[
        ("pt", ["-1.234.567,50 \u{A4}", "-1.234.567,50", "sáb. 5 set. 2026", "05/09/2026 14:07", "2:07 PM", "10:30:15 UTC"]),
        ("pt_BR", ["-1.234.567,50 R$", "-1.234.567,50", "sáb. 5 set. 2026", "05/09/2026 14:07", "2:07 PM", "10:30:15 UTC"]),
        ("pt_US", ["-1.234.567,50 US$", "-1.234.567,50", "sáb. 5 set. 2026", "05/09/2026 14:07", "2:07 PM", "10:30:15 UTC"]),
        ("pt_ES", ["-1.234.567,50 \u{20AC}", "-1.234.567,50", "sáb. 5 set. 2026", "05/09/2026 14:07", "2:07 PM", "10:30:15 UTC"]),
        ("pt_JP", ["-1.234.567,50 JP\u{A5}", "-1.234.567,50", "sáb. 5 set. 2026", "05/09/2026 14:07", "2:07 PM", "10:30:15 UTC"]),
        ("pt_XX", ["-1.234.567,50 \u{A4}", "-1.234.567,50", "sáb. 5 set. 2026", "05/09/2026 14:07", "2:07 PM", "10:30:15 UTC"]),
        (
            "pt_PT",
            [
                "-1\u{A0}234\u{A0}567,50 \u{20AC}",
                "-1\u{A0}234\u{A0}567,50",
                "sábado 5 set. 2026",
                "05/09/26, 14:07",
                "2:07 da tarde",
                "10:30:15 UTC",
            ],
        ),
        (
            "pt_AO",
            [
                "-1\u{A0}234\u{A0}567,50 Kz",
                "-1\u{A0}234\u{A0}567,50",
                "sábado 5 set. 2026",
                "05/09/26, 14:07",
                "2:07 da tarde",
                "10:30:15 UTC",
            ],
        ),
        (
            "pt_CH",
            [
                "-1\u{A0}234\u{A0}567,50 CHF",
                "-1\u{A0}234\u{A0}567,50",
                "sábado 5 set. 2026",
                "05/09/26, 14:07",
                "2:07 da tarde",
                "10:30:15 UTC",
            ],
        ),
        (
            "pt_FR",
            [
                "-1\u{A0}234\u{A0}567,50 \u{20AC}",
                "-1\u{A0}234\u{A0}567,50",
                "sábado 5 set. 2026",
                "05/09/26, 14:07",
                "2:07 da tarde",
                "10:30:15 UTC",
            ],
        ),
        (
            "pt_MZ",
            [
                "-1\u{A0}234\u{A0}567,50 MTn",
                "-1\u{A0}234\u{A0}567,50",
                "sábado 5 set. 2026",
                "05/09/26, 14:07",
                "2:07 da tarde",
                "10:30:15 UTC",
            ],
        ),
        (
            "pt_MO",
            [
                "-1\u{A0}234\u{A0}567,50 MOP$",
                "-1\u{A0}234\u{A0}567,50",
                "sábado 5 set. 2026",
                "05/09/26, 2:07\u{202F}da tarde",
                "2:07 da tarde",
                "10:30:15\u{202F}da manhã UTC",
            ],
        ),
    ]);
}

#[test]
fn a_fallback_locale_keeps_its_own_tag_and_bundle() {
    let euros = "-1\u{202F}234\u{202F}567,50 \u{20AC}";
    for (tag, expected) in [
        ("fr_MC", ["Bonjour Monaco|fr|base", "fr_MC", "français (Monaco)|MC|Monaco", euros]),
        ("fr-MC", ["Bonjour Monaco|fr|base", "fr_MC", "français (Monaco)|MC|Monaco", euros]),
        ("fr_FR", ["Bonjour France|fr|base", "fr_FR", "français (France)|FR|France", euros]),
        ("fr_RE", ["Bonjour|fr|base", "fr_RE", "français (La Réunion)|RE|La Réunion", euros]),
        ("de_LU", ["Hallo|de|base", "de_LU", "Deutsch (Luxemburg)|LU|Luxemburg", "-1.234.567,50 \u{20AC}"]),
    ] {
        assert_eq!(lines(renderer(tag), serde_json::json!({})), expected, "{tag}");
    }
    // No `messages_pt`: the base bundle. The other names come out as in Java too, whether the
    // tag has data of its own (ja_JP) or is written with another locale's.
    for (tag, bundle, name) in [
        ("pt_AO", "Hello|none|base", "português (Angola)|AO|Angola"),
        ("it_SM", "Hello|none|base", "italiano (San Marino)|SM|San Marino"),
        ("es_XX", "Hello|none|base", "español (XX)|XX|XX"),
        ("ja_JP", "Hello|none|base", "日本語 (日本)|JP|日本"),
    ] {
        let got = lines(renderer(tag), serde_json::json!({}));
        assert_eq!(got[..3], [bundle, tag, name], "{tag}");
    }
}

/// A tag written with another locale's data keeps its own region's currency sign, or `¤` when
/// Java has none for it: `#,##0.00 ¤` as JasperReports 6.20.6 fills it on Java 21.0.13.
#[test]
fn a_fallback_locale_keeps_its_own_currency() {
    for (tag, amount) in [
        ("pt_AO", "-1\u{A0}234\u{A0}567,50 Kz"),
        ("pt_MZ", "-1\u{A0}234\u{A0}567,50 MTn"),
        // The Cape Verdean escudo's sign is a zero-width space (U+200B) in Java.
        ("pt_CV", "-1\u{A0}234\u{A0}567,50 \u{200B}"),
        ("ja_JP", "-1,234,567.50 \u{FFE5}"),
        ("en_GB", "-1,234,567.50 \u{A3}"),
        ("es_JP", "-1.234.567,50 JPY"),
        ("en", "-1,234,567.50 \u{A4}"),
        ("es_XX", "-1.234.567,50 \u{A4}"),
        ("fr_MC", "-1\u{202F}234\u{202F}567,50 \u{20AC}"),
        ("de_LU", "-1.234.567,50 \u{20AC}"),
        ("it_SM", "-1.234.567,50 \u{20AC}"),
    ] {
        assert_eq!(lines(renderer(tag), serde_json::json!({}))[3], amount, "{tag}");
    }
}

/// `REPORT_LOCALE` given as a parameter picks the bundle, as in JasperReports.
#[test]
fn the_report_locale_parameter_picks_the_bundle() {
    let got = lines(renderer("en_US"), serde_json::json!({"REPORT_LOCALE": "fr_MC"}));
    assert_eq!(got[..2], ["Bonjour Monaco|fr|base", "fr_MC"]);
}

/// A tagged PDF is in the language asked for.
#[test]
fn a_tagged_pdf_is_in_the_language_asked_for() {
    for (tag, lang) in
        [("fr_MC", "/Lang (fr-MC)"), ("ja_JP", "/Lang (ja-JP)"), ("es", "/Lang (es)"), ("xx-yy-zz", "/Lang (en-US)")]
    {
        let pdf = renderer(tag).tagged(true).render_json(TEMPLATE, &serde_json::json!([]), &serde_json::json!({})).unwrap();
        assert!(pdf.windows(lang.len()).any(|w| w == lang.as_bytes()), "{tag}: {lang}");
    }
}

/// English regions are written with Java's data for each: separators and grouping (en_DE, en_CH,
/// en_SE...), the short month names (`Sept`), am/pm, the short date and time and `TIME()`; a
/// region Java has no English data for (en_FR) with en_US's (#183).
#[test]
fn english_regions_are_javas() {
    assert_formats(&[
        (
            "en_US",
            ["-1,234,567.50 $", "-1,234,567.50", "Sat 5 Sep 2026", "9/5/26, 2:07\u{202F}PM", "2:07 PM", "10:30:15\u{202F}AM UTC"],
        ),
        (
            "en",
            [
                "-1,234,567.50 \u{A4}",
                "-1,234,567.50",
                "Sat 5 Sep 2026",
                "9/5/26, 2:07\u{202F}PM",
                "2:07 PM",
                "10:30:15\u{202F}AM UTC",
            ],
        ),
        (
            "en_FR",
            [
                "-1,234,567.50 \u{20AC}",
                "-1,234,567.50",
                "Sat 5 Sep 2026",
                "9/5/26, 2:07\u{202F}PM",
                "2:07 PM",
                "10:30:15\u{202F}AM UTC",
            ],
        ),
        ("en_DE", ["-1.234.567,50 \u{20AC}", "-1.234.567,50", "Sat 5 Sept 2026", "05/09/2026, 14:07", "2:07 pm", "10:30:15 UTC"]),
        ("en_AT", ["-1.234.567,50 \u{20AC}", "-1.234.567,50", "Sat 5 Sept 2026", "05/09/2026, 14:07", "2:07 pm", "10:30:15 UTC"]),
        ("en_NL", ["-1.234.567,50 \u{20AC}", "-1.234.567,50", "Sat 5 Sept 2026", "05/09/2026, 14:07", "2:07 pm", "10:30:15 UTC"]),
        (
            "en_CH",
            [
                "-1\u{2019}234\u{2019}567.50 CHF",
                "-1\u{2019}234\u{2019}567.50",
                "Sat 5 Sept 2026",
                "05.09.2026, 14:07",
                "2:07 pm",
                "10:30:15 UTC",
            ],
        ),
        (
            "en_FI",
            [
                "-1\u{A0}234\u{A0}567,50 \u{20AC}",
                "-1\u{A0}234\u{A0}567,50",
                "Sat 5 Sept 2026",
                "05/09/2026, 14.07",
                "2:07 pm",
                "10.30.15 UTC",
            ],
        ),
        (
            "en_SE",
            [
                "-1\u{A0}234\u{A0}567,50 kr",
                "-1\u{A0}234\u{A0}567,50",
                "Sat 5 Sept 2026",
                "2026-09-05, 14:07",
                "2:07 pm",
                "10:30:15 UTC",
            ],
        ),
        (
            "en_ZA",
            [
                "-1\u{A0}234\u{A0}567,50 R",
                "-1\u{A0}234\u{A0}567,50",
                "Sat 5 Sept 2026",
                "2026/09/05, 14:07",
                "2:07 pm",
                "10:30:15 UTC",
            ],
        ),
        ("en_BE", ["-1.234.567,50 \u{20AC}", "-1.234.567,50", "Sat 5 Sept 2026", "05/09/26, 14:07", "2:07 pm", "10:30:15 UTC"]),
        ("en_DK", ["-1.234.567,50 kr.", "-1.234.567,50", "Sat 5 Sept 2026", "05/09/2026, 14.07", "2:07 pm", "10.30.15 UTC"]),
        ("en_SI", ["-1.234.567,50 \u{20AC}", "-1.234.567,50", "Sat 5 Sept 2026", "05/09/2026, 14:07", "2:07 pm", "10:30:15 UTC"]),
        ("en_GB", ["-1,234,567.50 \u{A3}", "-1,234,567.50", "Sat 5 Sept 2026", "05/09/2026, 14:07", "2:07 pm", "10:30:15 UTC"]),
        ("en_150", ["-1,234,567.50 \u{A4}", "-1,234,567.50", "Sat 5 Sept 2026", "05/09/2026, 14:07", "2:07 pm", "10:30:15 UTC"]),
        (
            "en_001",
            [
                "-1,234,567.50 \u{A4}",
                "-1,234,567.50",
                "Sat 5 Sept 2026",
                "05/09/2026, 2:07\u{202F}pm",
                "2:07 pm",
                "10:30:15\u{202F}am UTC",
            ],
        ),
        (
            "en_AU",
            [
                "-1,234,567.50 $",
                "-1,234,567.50",
                "Sat 5 Sept 2026",
                "5/9/26, 2:07\u{202F}pm",
                "2:07 pm",
                "10:30:15\u{202F}am UTC",
            ],
        ),
        (
            "en_CA",
            [
                "-1,234,567.50 $",
                "-1,234,567.50",
                "Sat 5 Sep 2026",
                "2026-09-05, 2:07\u{202F}p.m.",
                "2:07 p.m.",
                "10:30:15\u{202F}a.m. UTC",
            ],
        ),
        (
            "en_IE",
            ["-1,234,567.50 \u{20AC}", "-1,234,567.50", "Sat 5 Sept 2026", "05/09/2026, 14:07", "2:07 p.m.", "10:30:15 UTC"],
        ),
        (
            "en_IN",
            [
                "-1,234,567.50 \u{20B9}",
                "-1,234,567.50",
                "Sat 5 Sept 2026",
                "05/09/26, 2:07\u{202F}pm",
                "2:07 pm",
                "10:30:15\u{202F}am UTC",
            ],
        ),
        (
            "en_NZ",
            [
                "-1,234,567.50 $",
                "-1,234,567.50",
                "Sat 5 Sept 2026",
                "5/09/26, 2:07\u{202F}pm",
                "2:07 pm",
                "10:30:15\u{202F}am UTC",
            ],
        ),
        (
            "en_SG",
            [
                "-1,234,567.50 $",
                "-1,234,567.50",
                "Sat 5 Sept 2026",
                "5/9/26, 2:07\u{202F}pm",
                "2:07 pm",
                "10:30:15\u{202F}am UTC",
            ],
        ),
    ]);
}

/// Japanese, with Java's month and day names, 午前/午後, short date and time and `TIME()`, and
/// British English with `Sept` and a 24-hour clock (#190).
#[test]
fn japanese_and_british_are_javas() {
    assert_formats(&[
        ("ja", ["-1,234,567.50 \u{A4}", "-1,234,567.50", "土 5 9月 2026", "2026/09/05 14:07", "2:07 午後", "10:30:15 UTC"]),
        ("ja_JP", ["-1,234,567.50 \u{FFE5}", "-1,234,567.50", "土 5 9月 2026", "2026/09/05 14:07", "2:07 午後", "10:30:15 UTC"]),
        ("ja_US", ["-1,234,567.50 $", "-1,234,567.50", "土 5 9月 2026", "2026/09/05 14:07", "2:07 午後", "10:30:15 UTC"]),
        ("ja_DE", ["-1,234,567.50 \u{20AC}", "-1,234,567.50", "土 5 9月 2026", "2026/09/05 14:07", "2:07 午後", "10:30:15 UTC"]),
        ("en_GB", ["-1,234,567.50 \u{A3}", "-1,234,567.50", "Sat 5 Sept 2026", "05/09/2026, 14:07", "2:07 pm", "10:30:15 UTC"]),
    ]);
}
