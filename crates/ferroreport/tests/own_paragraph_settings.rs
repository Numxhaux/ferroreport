//! Text elements alike in everything but their paragraph settings (indents, tab stops, space
//! before) each keep their own (#240): two fields of the same expression, font, size,
//! alignment and line spacing, filled now, later, from a conditional style and with style
//! properties. Fixture 85 compares such a report with JasperReports 6.20.6.

use ferroreport::print::PrintItem;
use ferroreport::Renderer;

fn pages(template: &str, data: serde_json::Value) -> Vec<Vec<PrintItem>> {
    let report = ferroreport::parse(template).unwrap();
    let records = ferroreport::data::records_from_json(&report, &data).unwrap();
    let doc = Renderer::new().fill(&report, &records, Default::default()).unwrap();
    doc.pages.into_iter().map(|p| p.items).collect()
}

/// Every line drawn: (text, x, baseline).
fn lines(items: &[PrintItem], out: &mut Vec<(String, f32, f32)>) {
    for item in items {
        match item {
            PrintItem::Text(t) => out.extend(t.lines.iter().map(|l| (l.text.trim().to_string(), l.x, l.baseline))),
            PrintItem::Group(inner) | PrintItem::Transform(_, inner) | PrintItem::Paragraphs(_, inner) => lines(inner, out),
            PrintItem::Cell(_, inner) => lines(std::slice::from_ref(inner), out),
            _ => {}
        }
    }
}

/// Where the segment `text` is drawn in the left element (x < 250) and in the right one, on
/// each row: (x from the element's left edge, baseline) of each.
fn pairs(page: &[PrintItem], text: &str) -> Vec<((f32, f32), (f32, f32))> {
    let mut all = Vec::new();
    lines(page, &mut all);
    let at = |right: bool| -> Vec<(f32, f32)> {
        all.iter()
            .filter(|l| l.0 == text && (l.1 >= 270.0) == right)
            .map(|l| (l.1 - if right { 270.0 } else { 20.0 }, l.2))
            .collect()
    };
    let (left, right) = (at(false), at(true));
    assert_eq!(left.len(), right.len(), "{text}: {all:?}");
    assert!(!left.is_empty(), "no `{text}` in {all:?}");
    left.into_iter().zip(right).collect()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.5
}

const HEAD: &str = r#"<jasperReport name="t" pageWidth="500" pageHeight="800" columnWidth="460" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
    <style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="10"/>
    <style name="Odd" style="Base">
        <conditionalStyle>
            <conditionExpression><![CDATA[$V{REPORT_COUNT} % 2 == 1]]></conditionExpression>
            <style><paragraph leftIndent="5"/></style>
        </conditionalStyle>
    </style>
    <field name="note" class="java.lang.String"/>"#;

/// A report whose detail has two `$F{note}` fields at x 0 and 250, with the attributes `left`
/// and `right` on their `reportElement` and the `<paragraph>` `paragraph` on the right one.
fn report(left: &str, right: &str, paragraph: &str) -> String {
    format!(
        r#"{HEAD}
    <detail><band height="40">
        <textField><reportElement x="0" y="0" width="200" height="40" {left}/>
            <textElement/><textFieldExpression><![CDATA[$F{{note}}]]></textFieldExpression></textField>
        <textField><reportElement x="250" y="0" width="200" height="40" {right}/>
            <textElement>{paragraph}</textElement><textFieldExpression><![CDATA[$F{{note}}]]></textFieldExpression></textField>
    </band></detail></jasperReport>"#
    )
}

const PARAGRAPH: &str =
    r#"<paragraph firstLineIndent="10" leftIndent="20" spacingBefore="8"><tabStop position="100" alignment="Left"/></paragraph>"#;

/// The right element's text starts 30 points in (its indents), 8 points lower (its space
/// before), and its tab leads to its own stop, 100 points after its left indent; the left one's
/// to the first default stop, at 40.
fn assert_own_settings(page: &[PrintItem], left_indent: f32) {
    for ((lx, lb), (rx, rb)) in pairs(page, "a") {
        assert!(close(lx, left_indent) && close(rx, 30.0), "a at {lx} and {rx}");
        assert!(close(rb - lb, 8.0), "a on baselines {lb} and {rb}");
    }
    for ((lx, _), (rx, _)) in pairs(page, "b") {
        assert!(close(lx, 40.0) && close(rx, 120.0), "b at {lx} and {rx}");
    }
}

#[test]
fn fields_alike_but_for_their_paragraph_settings_keep_their_own() {
    let data = serde_json::json!([{"note": "a\tb"}, {"note": "a\tb"}]);
    // Printed now; then when the report ends, laid out after the rows (the setting of the
    // last element laid out must not stand for both).
    for time in ["", r#"evaluationTime="Report""#] {
        let t = report("", "", PARAGRAPH).replace("<textField>", &format!("<textField {time}>"));
        assert_own_settings(&pages(&t, data.clone())[0], 0.0);
    }
}

#[test]
fn conditional_styles_and_style_properties_keep_each_elements_own_settings() {
    let data = serde_json::json!([{"note": "a\tb"}, {"note": "a\tb"}]);
    // Both styled by a conditional style whose odd rows indent by 5: the right one's own
    // paragraph settings are over the style's.
    let t = report(r#"style="Odd""#, r#"style="Odd""#, PARAGRAPH);
    let page = &pages(&t, data.clone())[0];
    let a = pairs(page, "a");
    assert_eq!(a.len(), 2);
    assert!(close(a[0].0 .0, 5.0) && close(a[1].0 .0, 0.0), "{a:?}");
    assert!(a.iter().all(|((_, lb), (rx, rb))| close(*rx, 30.0) && close(rb - lb, 8.0)), "{a:?}");
    // A style property expression that changes nothing in the text keeps the right one's own.
    let property = r##"><propertyExpression name="net.sf.jasperreports.style.forecolor"><![CDATA["#000000"]]></propertyExpression></reportElement"##;
    let t = report("", "", PARAGRAPH).replacen(
        "/>\n            <textElement>",
        &format!("{property}>\n            <textElement>"),
        1,
    );
    assert!(t.contains("propertyExpression"));
    assert_own_settings(&pages(&t, data)[0], 0.0);
}
