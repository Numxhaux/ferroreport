//! Column footers keep their designed height, as JasperReports 6.20.6 and 7.1.1 fill them
//! (`JRVerticalFiller.fillColumnFooter` and `JRHorizontalFiller.fillColumnFooters` use
//! `fillFixedBand`: `JRFillBand.fill()`, overflow not allowed): a stretching text stretches only
//! down to the band's bottom and is cut there, what stretches with the band stays as designed,
//! and what is pushed below the bottom is not printed. The texts and sizes below are what both
//! print.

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

/// The rectangles of a page from `top` down: (y, height), top to bottom.
fn rects(items: &[PrintItem], top: f32) -> Vec<(f32, f32)> {
    let mut out: Vec<(f32, f32)> = items
        .iter()
        .filter_map(|i| if let PrintItem::Rect { y, h, .. } = i { Some((*y, *h)) } else { None })
        .filter(|r| r.0 >= top)
        .collect();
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
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/74-column-footer-no-stretch")
}

fn fixture_data() -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(fixture().join("data.json")).unwrap()).unwrap()
}

/// The lines that follow `first` on a page, up to `n` of them.
fn lines_from(page: &[String], first: &str, n: usize) -> Vec<String> {
    let at = page.iter().position(|t| t.starts_with(first)).unwrap_or_else(|| panic!("no {first:?} in {page:?}"));
    page[at..].iter().take(n).cloned().collect()
}

/// Every column footer of `doc`: its text keeps the two lines that fit above the band's bottom,
/// the frame beside it grows with its own text (which fits), and the text floating below is
/// left out.
fn check_footer_texts(doc: &ferroreport::print::PrintDocument, columns: &[(usize, usize, &str)]) {
    let pages = pages(doc);
    for page in &pages {
        assert!(!page.iter().any(|t| t.starts_with("floats below")), "{page:?}");
        assert!(!page.iter().any(|t| t.contains("cut at the band")), "{page:?}");
    }
    for &(page, column, sum) in columns {
        let first = format!("Column {column} of page {page}: a total");
        assert_eq!(
            lines_from(&pages[page - 1], &first, 4),
            [first.as_str(), "carried over to the next", &format!("Sum {sum}"), "here"]
        );
    }
}

#[test]
fn column_footers_of_the_fixture_are_cut_at_their_designed_height() {
    let template = std::fs::read_to_string(fixture().join("report.jrxml")).unwrap();
    let doc = fill(&fixture(), &template, &fixture_data());
    assert_eq!(doc.pages.len(), 2);
    check_footer_texts(&doc, &[(1, 1, "785"), (1, 2, "747"), (2, 1, "678")]);
    // The rectangles that stretch with the band (ContainerHeight, ContainerBottom) keep their
    // designed size: the column footers start at 260, above the page footer.
    assert_eq!(rects(&doc.pages[0].items, 260.0), [(262.0, 20.0), (262.0, 20.0), (266.0, 8.0), (266.0, 8.0)]);
    assert_eq!(rects(&doc.pages[1].items, 260.0), [(262.0, 20.0), (266.0, 8.0)]);
}

#[test]
fn a_floating_column_footer_keeps_its_height_too() {
    let template = std::fs::read_to_string(fixture().join("report.jrxml"))
        .unwrap()
        .replace(" columnCount=\"2\"", " isFloatColumnFooter=\"true\" columnCount=\"2\"");
    let doc = fill(&fixture(), &template, &fixture_data());
    assert_eq!(doc.pages.len(), 2);
    check_footer_texts(&doc, &[(1, 1, "785"), (1, 2, "747"), (2, 1, "678")]);
    // Right below the last row of each column: 14 rows from 60 on page 1, 12 from 36 on page 2.
    assert_eq!(rects(&doc.pages[0].items, 250.0), [(258.0, 20.0), (258.0, 20.0), (262.0, 8.0), (262.0, 8.0)]);
    assert_eq!(rects(&doc.pages[1].items, 200.0), [(206.0, 20.0), (210.0, 8.0)]);
}

/// The fixture's template as a subreport with one column, without its title.
fn subreport() -> String {
    // Git may check the fixture out with CRLF line ends (Windows).
    let template = std::fs::read_to_string(fixture().join("report.jrxml")).unwrap().replace("\r\n", "\n");
    let start = template.find("\t<title>").unwrap();
    let end = template.find("</title>\n").unwrap() + "</title>\n".len();
    let template = format!("{}{}", &template[..start], &template[end..]);
    template
        .replace(" columnCount=\"2\"", "")
        .replace("pageWidth=\"420\"", "pageWidth=\"380\"")
        .replace("columnWidth=\"185\" columnSpacing=\"10\"", "columnWidth=\"380\"")
        .replace(
            "leftMargin=\"20\" rightMargin=\"20\" topMargin=\"20\" bottomMargin=\"20\"",
            "leftMargin=\"0\" rightMargin=\"0\" topMargin=\"0\" bottomMargin=\"0\"",
        )
}

const MASTER: &str = r#"<jasperReport xmlns="http://jasperreports.sourceforge.net/jasperreports" name="master" pageWidth="420" pageHeight="500" columnWidth="380" leftMargin="20" rightMargin="20" topMargin="20" bottomMargin="20">
	<style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="8"/>
	<field name="title" class="java.lang.String"/>
	<field name="items" class="java.util.List"/>
	<detail><band height="40">
		<textField><reportElement x="0" y="0" width="380" height="14"/><textFieldExpression><![CDATA[$F{title}]]></textFieldExpression></textField>
		<subreport><reportElement x="0" y="14" width="380" height="20"/>
			<dataSourceExpression><![CDATA[new net.sf.jasperreports.engine.data.JRMapCollectionDataSource($F{items})]]></dataSourceExpression>
			<subreportExpression><![CDATA["sub.jasper"]]></subreportExpression>
		</subreport>
		<staticText><reportElement positionType="Float" x="0" y="34" width="380" height="6"/><textElement><font size="5"/></textElement><text><![CDATA[after the subreport]]></text></staticText>
	</band></detail>
</jasperReport>"#;

#[test]
fn a_subreport_column_footer_keeps_its_height() {
    let dir = std::env::temp_dir().join(format!("ferroreport-column-footer-height-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("sub.jrxml"), subreport()).unwrap();
    let items = |n: i64, step: i64| -> Vec<serde_json::Value> {
        (1..=n).map(|i| serde_json::json!({ "name": format!("Item {i}"), "amount": i * step })).collect()
    };
    let data = serde_json::json!([{ "title": "First", "items": items(5, 7) }, { "title": "Second", "items": items(2, 3) }]);
    let doc = fill(&dir, MASTER, &data);
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(doc.pages.len(), 1);
    check_footer_texts(&doc, &[(1, 1, "105")]);
    let page = &pages(&doc)[0];
    assert_eq!(lines_from(page, "Sum 9", 2), ["Sum 9", "here"]);
    // Each subreport's column footer (24 pt) follows its rows, and its page footer that (the
    // 16 pt rectangles are the second subreport's column header).
    let footers: Vec<(f32, f32)> = rects(&doc.pages[0].items, 100.0).into_iter().filter(|r| r.1 != 16.0).collect();
    assert_eq!(footers, [(122.0, 20.0), (126.0, 8.0), (226.0, 20.0), (230.0, 8.0)]);
}
