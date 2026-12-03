//! Page footers keep their designed height, as JasperReports 6.20.6 and 7.1.1 fill them
//! (`JRFillBand.fill()`, overflow not allowed): a stretching text stretches only down to the
//! band's bottom and is cut there, what stretches with the band stays as designed, and what
//! is pushed below the bottom is not printed. The texts and sizes below are what both print.

use ferroreport::print::PrintItem;
use ferroreport::Renderer;
use std::path::{Path, PathBuf};

fn texts(items: &[PrintItem], out: &mut Vec<String>) {
    for item in items {
        match item {
            PrintItem::Text(t) => out.extend(t.lines.iter().map(|l| l.text.clone())),
            PrintItem::Cell(_, inner) => texts(std::slice::from_ref(inner), out),
            PrintItem::Group(inner) => texts(inner, out),
            _ => {}
        }
    }
}

/// The rectangles of a page: (y, height), top to bottom.
fn rects(items: &[PrintItem]) -> Vec<(f32, f32)> {
    let mut out: Vec<(f32, f32)> =
        items.iter().filter_map(|i| if let PrintItem::Rect { y, h, .. } = i { Some((*y, *h)) } else { None }).collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}

fn fill(dir: &Path, template: &str, data: &serde_json::Value) -> ferroreport::print::PrintDocument {
    let mut renderer = Renderer::new().resource_dir(dir);
    let report = renderer.parse(template).unwrap();
    let records = ferroreport::data::records_from_json(&report, data).unwrap();
    renderer.fill(&report, &records, Default::default()).unwrap()
}

/// The texts of each page, in the order they were printed.
fn pages(doc: &ferroreport::print::PrintDocument) -> Vec<Vec<String>> {
    doc.pages
        .iter()
        .map(|p| {
            let mut out = Vec::new();
            texts(&p.items, &mut out);
            out
        })
        .collect()
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/72-page-footer-no-stretch")
}

/// The lines that follow `first` on a page, up to `n` of them.
fn lines_from(page: &[String], first: &str, n: usize) -> Vec<String> {
    let at = page.iter().position(|t| t.starts_with(first)).unwrap_or_else(|| panic!("no {first:?} in {page:?}"));
    page[at..].iter().take(n).cloned().collect()
}

#[test]
fn footers_of_the_fixture_are_cut_at_their_designed_height() {
    let dir = fixture();
    let template = std::fs::read_to_string(dir.join("report.jrxml")).unwrap();
    let data: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("data.json")).unwrap()).unwrap();
    let doc = fill(&dir, &template, &data);
    let pages = pages(&doc);
    assert_eq!(pages.len(), 3);
    for (i, page) in pages.iter().enumerate() {
        let n = i + 1;
        // The page footer's text keeps the one line that fits in its 20 pt band; the text that
        // floats below "Page N" is pushed past the bottom and not printed.
        if n < 3 {
            assert!(page.contains(&format!("Page {n}: a footer text long enough to wrap over")), "{page:?}");
            assert!(!page.iter().any(|t| t.starts_with("three lines") || t.starts_with("lines, cut")), "{page:?}");
        }
        assert!(!page.contains(&"floats".to_string()), "{page:?}");
    }
    // The table's column footers are its page footer: the Net cell keeps the three lines that
    // fit in the 32 pt band and the column group's cell, floating below it, is not printed.
    // On the last page they print in a group footer, which grows.
    for (page, net) in pages.iter().zip(["666", "1457"]) {
        let first = format!("Net so far {net},");
        assert_eq!(lines_from(page, "Net so far", 3), [first.as_str(), "carried over to the", "next page of the"]);
        assert!(!page.contains(&"table".to_string()), "{page:?}");
        assert!(!page.contains(&"Amounts carried over".to_string()), "{page:?}");
    }
    assert_eq!(lines_from(&pages[2], "Net so far", 4), ["Net so far 1665,", "carried over to the", "next page of the", "table"]);
    assert!(pages[2].contains(&"Amounts carried over".to_string()));
    // The last page footer: two of the text's three lines fit.
    assert_eq!(
        lines_from(&pages[2], "Last page 3", 2),
        ["Last page 3: the last page footer does not", "grow either: this text, three lines long, is cut"]
    );
    // The frame's text fits in the band: it grows the frame as anywhere else.
    assert_eq!(lines_from(&pages[2], "A frame", 2), ["A frame in the last page footer, with", "a text that wraps"]);
    // The rectangles that stretch with the band (ContainerHeight, ContainerBottom) keep their
    // designed size: the last page footer's band starts at 270.
    assert_eq!(
        rects(&doc.pages[2].items).iter().filter(|r| r.0 >= 270.0).copied().collect::<Vec<_>>(),
        [(272.0, 26.0), (276.0, 10.0)]
    );
}

/// The report of #191: a 20 pt page footer with a stretching text and a rectangle that
/// stretches with the band.
const REPORT: &str = r#"<jasperReport xmlns="http://jasperreports.sourceforge.net/jasperreports" name="pf" pageWidth="300" pageHeight="200" columnWidth="260" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
	<style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="8"/>
	<field name="name" class="java.lang.String"/>
	<detail><band height="14"><textField><reportElement x="0" y="0" width="200" height="14"/><textFieldExpression><![CDATA[$F{name}]]></textFieldExpression></textField></band></detail>
	<pageFooter><band height="20">
		<rectangle><reportElement stretchType="ContainerHeight" x="0" y="2" width="260" height="16"/></rectangle>
		<textField textAdjust="StretchHeight"><reportElement x="4" y="2" width="120" height="16"/><textFieldExpression><![CDATA["Page " + $V{PAGE_NUMBER} + " has a long footer text that wraps over several lines and would make the band taller"]]></textFieldExpression></textField>
	</band></pageFooter>
</jasperReport>"#;

fn rows(n: usize) -> serde_json::Value {
    serde_json::Value::Array((1..=n).map(|i| serde_json::json!({ "name": format!("Row {i}") })).collect())
}

#[test]
fn a_stretching_text_does_not_make_the_page_footer_taller() {
    let doc = fill(&fixture(), REPORT, &rows(11));
    assert_eq!(doc.pages.len(), 2);
    for (i, page) in pages(&doc).iter().enumerate() {
        // One line fits in the 16 pt text: JasperReports cuts it there.
        assert_eq!(page.last().unwrap(), &format!("Page {} has a long footer text", i + 1));
    }
    for page in &doc.pages {
        assert_eq!(rects(&page.items), [(162.0, 16.0)]);
    }
}

/// A subreport's page footer, on the pages the subreport goes on past and after its last row,
/// and the page footer of a summary printed with it (isSummaryWithPageHeaderAndFooter).
const MASTER: &str = r#"<jasperReport xmlns="http://jasperreports.sourceforge.net/jasperreports" name="main" pageWidth="300" pageHeight="260" columnWidth="260" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20" isSummaryWithPageHeaderAndFooter="true">
	<style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="8"/>
	<field name="rows" class="java.util.List"/>
	<detail><band height="40">
		<subreport><reportElement x="0" y="0" width="260" height="40"/>
			<dataSourceExpression><![CDATA[new net.sf.jasperreports.engine.data.JRMapCollectionDataSource($F{rows})]]></dataSourceExpression>
			<subreportExpression><![CDATA["sub.jasper"]]></subreportExpression>
		</subreport>
	</band></detail>
	<pageFooter><band height="14">
		<rectangle><reportElement stretchType="ContainerHeight" x="0" y="0" width="260" height="14"/></rectangle>
		<textField textAdjust="StretchHeight"><reportElement x="2" y="0" width="100" height="14"/><textFieldExpression><![CDATA["Main page " + $V{PAGE_NUMBER} + " footer which wraps"]]></textFieldExpression></textField>
	</band></pageFooter>
	<summary><band height="20"><staticText><reportElement x="0" y="0" width="200" height="20"/><text><![CDATA[Summary]]></text></staticText></band></summary>
</jasperReport>"#;

const SUB: &str = r#"<jasperReport xmlns="http://jasperreports.sourceforge.net/jasperreports" name="sub" pageWidth="260" pageHeight="200" columnWidth="260" leftMargin="0" rightMargin="0" topMargin="0" bottomMargin="0">
	<style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="8"/>
	<field name="name" class="java.lang.String"/>
	<variable name="n" class="java.lang.Integer" calculation="Count"><variableExpression><![CDATA[$F{name}]]></variableExpression></variable>
	<detail><band height="14"><textField><reportElement x="0" y="0" width="200" height="14"/><textFieldExpression><![CDATA[$F{name}]]></textFieldExpression></textField></band></detail>
	<pageFooter><band height="16">
		<rectangle><reportElement stretchType="ContainerHeight" x="0" y="0" width="260" height="16"/></rectangle>
		<textField textAdjust="StretchHeight"><reportElement x="2" y="2" width="140" height="12"/><textFieldExpression><![CDATA["Sub footer after " + $V{n} + " rows, with a text that wraps over lines"]]></textFieldExpression></textField>
	</band></pageFooter>
</jasperReport>"#;

#[test]
fn a_subreport_page_footer_keeps_its_height_too() {
    let dir = std::env::temp_dir().join(format!("ferroreport-footer-height-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("sub.jrxml"), SUB).unwrap();
    let data = serde_json::json!([{ "rows": rows(24) }]);
    let doc = fill(&dir, MASTER, &data);
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(doc.pages.len(), 2);
    let footers: Vec<Vec<String>> = pages(&doc)
        .iter()
        .map(|p| p.iter().filter(|t| t.contains("footer") || t.starts_with("Summary") || *t == "lines").cloned().collect())
        .collect();
    assert_eq!(
        footers,
        [
            vec!["Sub footer after 13 rows, with a", "Main page 1 footer"],
            vec!["Sub footer after 24 rows, with a", "Summary", "Main page 2 footer"]
        ]
    );
    // The subreport's footer rectangle (16 pt) and the page's (14 pt), as designed.
    for page in &doc.pages {
        assert_eq!(rects(&page.items).iter().map(|r| r.1).collect::<Vec<_>>(), [16.0, 14.0]);
    }
}
