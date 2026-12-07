//! Paragraph spacing (`<paragraph spacingBefore spacingAfter>`): JasperReports 6.20.6 and 7.1.1
//! add the space before once, above the first line of a text (not before each of its
//! paragraphs), in the height it needs, in what fits and in where its lines sit; the space after
//! changes nothing in the PDF. Fixture 82 compares a whole report with both.

use ferroreport::print::PrintItem;
use ferroreport::Renderer;

fn pages(template: &str, data: serde_json::Value) -> Vec<Vec<PrintItem>> {
    let report = ferroreport::parse(template).unwrap();
    let records = ferroreport::data::records_from_json(&report, &data).unwrap();
    let doc = Renderer::new().fill(&report, &records, Default::default()).unwrap();
    doc.pages.into_iter().map(|p| p.items).collect()
}

fn flat(items: &[PrintItem]) -> Vec<&PrintItem> {
    let mut out = Vec::new();
    for item in items {
        match item {
            PrintItem::Group(inner) | PrintItem::Transform(_, inner) | PrintItem::Paragraphs(_, inner) => out.extend(flat(inner)),
            PrintItem::Cell(_, inner) => out.extend(flat(std::slice::from_ref(inner))),
            other => out.push(other),
        }
    }
    out
}

/// Every line drawn: (text, baseline).
fn lines(items: &[PrintItem]) -> Vec<(String, f32)> {
    flat(items)
        .into_iter()
        .filter_map(|i| match i {
            PrintItem::Text(t) => Some(t.lines.iter().map(|l| (l.text.clone(), l.baseline)).collect::<Vec<_>>()),
            _ => None,
        })
        .flatten()
        .collect()
}

fn baseline(items: &[PrintItem], text: &str) -> f32 {
    let all = lines(items);
    all.iter().find(|l| l.0 == text).unwrap_or_else(|| panic!("no line `{text}` in {all:?}")).1
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

const HEAD: &str = r#"<jasperReport name="t" whenNoDataType="AllSectionsNoDetail" pageWidth="400" pageHeight="600" columnWidth="360" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
    <style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="10"/>"#;

/// Two texts side by side with the `<paragraph>` attributes `common`, the second also with
/// `spacing`: the baselines of its lines less those of the first one's.
fn shifts(attrs: &str, common: &str, spacing: &str, text: [&str; 2]) -> Vec<f32> {
    let t = format!(
        r#"{HEAD}
    <title><band height="200">
        <staticText><reportElement x="0" y="0" width="170" height="120"/><textElement {attrs}><paragraph {common}/></textElement><text><![CDATA[{}]]></text></staticText>
        <staticText><reportElement x="180" y="0" width="170" height="120"/><textElement {attrs}><paragraph {common} {spacing}/></textElement><text><![CDATA[{}]]></text></staticText>
    </band></title></jasperReport>"#,
        text[0], text[1]
    );
    let page = &pages(&t, serde_json::json!([]))[0];
    let all = lines(page);
    let (a, b): (Vec<_>, Vec<_>) = all.iter().partition(|l| l.0.starts_with('a'));
    assert_eq!(a.len(), b.len(), "{all:?}");
    a.iter().zip(&b).map(|(x, y)| y.1 - x.1).collect()
}

#[test]
fn the_space_before_goes_above_the_first_line_only() {
    let text = ["a1\na2\na3", "b1\nb2\nb3"];
    // Every line moves down by the space before: the paragraphs after the first get none.
    let d = shifts("", "", r#"spacingBefore="12""#, text);
    assert!(d.iter().all(|&d| close(d, 12.0)), "{d:?}");
    // Middle: by half of it, as the text is that much taller; bottom: not at all.
    let d = shifts(r#"verticalAlignment="Middle""#, "", r#"spacingBefore="12""#, text);
    assert!(d.iter().all(|&d| close(d, 6.0)), "{d:?}");
    let d = shifts(r#"verticalAlignment="Bottom""#, "", r#"spacingBefore="12""#, text);
    assert!(d.iter().all(|&d| close(d, 0.0)), "{d:?}");
    // With other line spacing, in styled text, and with indents, the same.
    let d = shifts("", r#"lineSpacing="1_1_2""#, r#"spacingBefore="7""#, text);
    assert!(d.iter().all(|&d| close(d, 7.0)), "{d:?}");
    let d = shifts(r#"markup="styled""#, r#"lineSpacing="Fixed" lineSpacingSize="15""#, r#"spacingBefore="7""#, text);
    assert!(d.iter().all(|&d| close(d, 7.0)), "{d:?}");
    let d = shifts("", r#"firstLineIndent="10" lineSpacing="Double""#, r#"spacingBefore="9""#, text);
    assert!(d.iter().all(|&d| close(d, 9.0)), "{d:?}");
    // The space after changes nothing.
    let d = shifts("", "", r#"spacingAfter="30""#, text);
    assert!(d.iter().all(|&d| close(d, 0.0)), "{d:?}");
}

#[test]
fn the_space_before_counts_in_the_height_and_in_what_fits() {
    let t = format!(
        r#"{HEAD}
    <title><band height="200">
        <textField isStretchWithOverflow="true"><reportElement x="0" y="0" width="170" height="10"/>
            <textElement/><textFieldExpression><![CDATA["a1\na2"]]></textFieldExpression></textField>
        <staticText><reportElement positionType="Float" x="0" y="20" width="170" height="15"/><text><![CDATA[a below]]></text></staticText>
        <textField isStretchWithOverflow="true"><reportElement x="180" y="0" width="170" height="10"/>
            <textElement><paragraph spacingBefore="15"/></textElement><textFieldExpression><![CDATA["b1\nb2"]]></textFieldExpression></textField>
        <staticText><reportElement positionType="Float" x="180" y="20" width="170" height="15"/><text><![CDATA[b below]]></text></staticText>
        <staticText><reportElement x="0" y="100" width="170" height="40"/><text><![CDATA[c1
c2
c3]]></text></staticText>
        <staticText><reportElement x="180" y="100" width="170" height="40"/><textElement><paragraph spacingBefore="15"/></textElement><text><![CDATA[d1
d2
d3]]></text></staticText>
    </band></title></jasperReport>"#
    );
    let page = &pages(&t, serde_json::json!([]))[0];
    // The stretching text is 15 points taller, in whole points: what floats below it moves.
    let moved = baseline(page, "b below") - baseline(page, "a below");
    assert!((14.0..=16.0).contains(&moved), "{moved}");
    // Three lines fit in 40 points, two with 15 points above them.
    let texts: Vec<String> = lines(page).into_iter().map(|l| l.0).collect();
    assert!(texts.contains(&"c3".to_string()) && texts.contains(&"d2".to_string()), "{texts:?}");
    assert!(!texts.contains(&"d3".to_string()), "{texts:?}");
}

#[test]
fn styles_conditional_styles_and_style_properties_set_the_space_before() {
    let t = r#"<jasperReport name="t" whenNoDataType="AllSectionsNoDetail" pageWidth="400" pageHeight="600" columnWidth="360" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
    <style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="10"/>
    <style name="Spaced" style="Base"><paragraph spacingBefore="10" spacingAfter="4"/></style>
    <style name="MoreSpaced" style="Spaced"><paragraph spacingBefore="20"/></style>
    <style name="Even" style="Base">
        <conditionalStyle>
            <conditionExpression><![CDATA[$V{REPORT_COUNT} % 2 == 0]]></conditionExpression>
            <style><paragraph spacingBefore="12"/></style>
        </conditionalStyle>
    </style>
    <field name="n" class="java.lang.Integer"/>
    <title><band height="40">
        <staticText><reportElement x="0" y="0" width="80" height="40"/><text><![CDATA[plain]]></text></staticText>
        <staticText><reportElement style="Spaced" x="90" y="0" width="80" height="40"/><text><![CDATA[spaced]]></text></staticText>
        <staticText><reportElement style="MoreSpaced" x="180" y="0" width="80" height="40"/><text><![CDATA[more]]></text></staticText>
        <staticText><reportElement x="270" y="0" width="80" height="40">
            <property name="net.sf.jasperreports.style.paragraph.spacingBefore" value="16"/>
        </reportElement><text><![CDATA[property]]></text></staticText>
    </band></title>
    <detail><band height="30">
        <textField><reportElement style="Even" x="0" y="0" width="80" height="30"/>
            <textFieldExpression><![CDATA["row " + $F{n}]]></textFieldExpression></textField>
        <textField><reportElement x="90" y="0" width="80" height="30">
            <propertyExpression name="net.sf.jasperreports.style.paragraph.spacingBefore"><![CDATA[$F{n} == 3 ? null : String.valueOf($F{n} * 4)]]></propertyExpression>
        </reportElement>
            <textFieldExpression><![CDATA["value " + $F{n}]]></textFieldExpression></textField>
    </band></detail></jasperReport>"#;
    let page = &pages(t, serde_json::json!([{"n": 1}, {"n": 2}, {"n": 3}, {"n": 4}]))[0];
    let top = baseline(page, "plain");
    assert!(close(baseline(page, "spaced") - top, 10.0));
    assert!(close(baseline(page, "more") - top, 20.0));
    assert!(close(baseline(page, "property") - top, 16.0));
    for n in 1..=4 {
        let row = baseline(page, &format!("row {n}"));
        let row_top = top + 10.0 + 30.0 * n as f32;
        // Only even rows take the conditional style's space.
        let want = if n % 2 == 0 { 12.0 } else { 0.0 };
        assert!(close(row - row_top, want), "row {n}: {}", row - row_top);
        // An expression without a value leaves the template's (none), not the last row's.
        let want = if n == 3 { 0.0 } else { 4.0 * n as f32 };
        let value = baseline(page, &format!("value {n}"));
        assert!(close(value - row_top, want), "value {n}: {}", value - row_top);
    }
}

#[test]
fn rotated_text_has_the_space_before_its_first_line() {
    let t = format!(
        r#"{HEAD}
    <title><band height="200">
        <staticText><reportElement x="0" y="0" width="60" height="150"/><textElement rotation="Left"/><text><![CDATA[a1]]></text></staticText>
        <staticText><reportElement x="100" y="0" width="60" height="150"/><textElement rotation="Left"><paragraph spacingBefore="10"/></textElement><text><![CDATA[b1]]></text></staticText>
    </band></title></jasperReport>"#
    );
    let page = &pages(&t, serde_json::json!([]))[0];
    // Laid out in the turned box: the baseline is ten points further from its top, the
    // element's left edge.
    let d = baseline(page, "b1") - baseline(page, "a1");
    assert!(close(d, 10.0), "{d}");
}
