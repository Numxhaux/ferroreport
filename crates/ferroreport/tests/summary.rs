//! A summary longer than the page: its tables, lists and subreports go on over the next pages,
//! as in the other bands (issue #169). The template is fixtures/71-summary-table-split, with
//! the report's summary attributes and the band's splitType changed; every expectation below
//! is what JasperReports 6.20.6 and 7.1.1 print for it (both the same, pixel for pixel).

use ferroreport::print::{PrintItem, PrintText};
use ferroreport::Renderer;
use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/71-summary-table-split")
}

/// Every line of text in the document: (page, baseline, text), in the order of the page.
fn lines(template: &str, resources: Option<&Path>) -> Vec<(usize, f32, String)> {
    let mut renderer = Renderer::new();
    if let Some(dir) = resources {
        renderer = renderer.resource_dir(dir);
    }
    let report = renderer.parse(template).unwrap();
    let data: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(fixture().join("data.json")).unwrap()).unwrap();
    let records = ferroreport::data::records_from_json(&report, &data).unwrap();
    let doc = renderer.fill(&report, &records, Default::default()).unwrap();
    fn walk(item: &PrintItem, page: usize, out: &mut Vec<(usize, f32, String)>) {
        match item {
            PrintItem::Text(PrintText { lines, .. }) => out.extend(lines.iter().map(|l| (page, l.baseline, l.text.clone()))),
            PrintItem::Cell(_, inner) => walk(inner, page, out),
            PrintItem::Group(items) | PrintItem::Paragraphs(_, items) => items.iter().for_each(|i| walk(i, page, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for (page, p) in doc.pages.iter().enumerate() {
        let mut on_page = Vec::new();
        p.items.iter().for_each(|i| walk(i, page + 1, &mut on_page));
        on_page.sort_by(|a, b| a.1.total_cmp(&b.1));
        out.extend(on_page);
    }
    out
}

/// What each page holds, in short: the page header and footer, the summary's texts, and the
/// table's and list's rows as ranges ("Item 01-12").
fn pages(lines: &[(usize, f32, String)]) -> Vec<String> {
    let count = lines.iter().map(|l| l.0).max().unwrap_or(0);
    (1..=count)
        .map(|page| {
            let mut parts: Vec<String> = Vec::new();
            let mut run: Option<(String, String, String)> = None;
            for (_, _, text) in lines.iter().filter(|l| l.0 == page) {
                let row = text.split_once(' ').filter(|(kind, n)| {
                    matches!(*kind, "Item" | "Note") && n.len() == 2 && n.bytes().all(|b| b.is_ascii_digit())
                });
                if let Some((kind, n)) = row {
                    match &mut run {
                        Some((k, _, last)) if k == kind => *last = n.to_string(),
                        _ => {
                            parts.extend(run.take().map(|(k, a, b)| format!("{k} {a}-{b}")));
                            run = Some((kind.to_string(), n.to_string(), n.to_string()));
                        }
                    }
                    continue;
                }
                let label = match text.as_str() {
                    t if t.starts_with("Page header") => "header",
                    t if t.starts_with("Page ") => "footer",
                    t if t.starts_with("Summary:") => "summary",
                    t if t.starts_with("A list of notes") => "list",
                    t if t.starts_with("The end") => "end",
                    _ => continue,
                };
                parts.extend(run.take().map(|(k, a, b)| format!("{k} {a}-{b}")));
                parts.push(label.to_string());
            }
            parts.extend(run.take().map(|(k, a, b)| format!("{k} {a}-{b}")));
            parts.join(", ")
        })
        .collect()
}

fn template(edit: impl Fn(String) -> String) -> String {
    edit(std::fs::read_to_string(fixture().join("report.jrxml")).unwrap())
}

fn report_attrs(attrs: &str) -> impl Fn(String) -> String + '_ {
    move |t| t.replacen(r#"name="summary_table_split""#, &format!(r#"name="summary_table_split" {attrs}"#), 1)
}

fn baseline(lines: &[(usize, f32, String)], page: usize, prefix: &str) -> f32 {
    lines.iter().find(|l| l.0 == page && l.2.starts_with(prefix)).unwrap_or_else(|| panic!("{prefix} on page {page}")).1
}

#[test]
fn a_summary_table_and_list_go_on_over_the_next_pages() {
    // The summary starts under the detail; the pages it goes on over have no page header or
    // footer. Rows 13 to 30 were dropped before (two pages instead of four).
    let all = lines(&template(|t| t), None);
    assert_eq!(
        pages(&all),
        ["header, summary, Item 01-12, footer", "Item 13-30, list", "Note 01-20", "Note 21-24, end",],
        "{all:?}"
    );
}

#[test]
fn a_summary_with_page_header_and_footer_splits_between_them() {
    let all = lines(&template(report_attrs(r#"isSummaryWithPageHeaderAndFooter="true""#)), None);
    assert_eq!(
        pages(&all),
        [
            "header, summary, Item 01-12, footer",
            "header, Item 13-29, footer",
            "header, Item 30-30, list, Note 01-13, footer",
            "header, Note 14-24, end, footer",
        ],
        "{all:?}"
    );
    // Where the table goes on with a single row, the text floating under it keeps the table's
    // own height (50) below the table's top: 40 points under the row, as in JasperReports.
    let gap = baseline(&all, 3, "A list of notes") - baseline(&all, 3, "Item 30");
    assert!((gap - 40.0).abs() < 0.01, "{gap}");
}

#[test]
fn a_summary_on_a_new_page_splits_too() {
    let alone = ["header, footer", "summary, Item 01-19", "Item 20-30, list, Note 01-07", "Note 08-24, end"];
    let new_page = lines(&template(report_attrs(r#"isSummaryNewPage="true""#)), None);
    assert_eq!(pages(&new_page), alone, "{new_page:?}");
    // splitType="Prevent": the summary moves to a page of its own, then goes on as it must.
    let prevent =
        lines(&template(|t| t.replacen(r#"<band height="160">"#, r#"<band height="160" splitType="Prevent">"#, 1)), None);
    assert_eq!(pages(&prevent), alone, "{prevent:?}");
    // A summary whose own height does not fit under the detail starts on the next page.
    let tall_detail = lines(&template(|t| t.replacen(r#"<band height="40">"#, r#"<band height="200">"#, 1)), None);
    assert_eq!(pages(&tall_detail), alone, "{tall_detail:?}");

    let both = lines(&template(report_attrs(r#"isSummaryNewPage="true" isSummaryWithPageHeaderAndFooter="true""#)), None);
    assert_eq!(
        pages(&both),
        [
            "header, footer",
            "header, summary, Item 01-16, footer",
            // The list (40 points tall) does not fit under its title: it moves whole, even
            // though its first rows would fit.
            "header, Item 17-30, list, footer",
            "header, Note 01-17, footer",
            "header, Note 18-24, end, footer",
        ],
        "{both:?}"
    );
}

#[test]
fn a_table_or_subreport_whose_own_height_does_not_fit_moves_whole() {
    // splitType="Immediate" under a tall detail: the summary's title fits on the first page,
    // and the table (50 points) does not, so it starts on the next page, though its header and
    // first row would fit; the same for a subreport in its place.
    let immediate = |t: String| {
        t.replacen(r#"<band height="40">"#, r#"<band height="200">"#, 1).replacen(
            r#"<band height="160">"#,
            r#"<band height="160" splitType="Immediate">"#,
            1,
        )
    };
    let want = ["header, summary, footer", "Item 01-20", "Item 21-30, list, Note 01-08", "Note 09-24, end"];
    let table = lines(&template(immediate), None);
    assert_eq!(pages(&table), want, "{table:?}");

    let dir = std::env::temp_dir().join(format!("ferroreport-summary-sub-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("sub.jrxml"),
        r##"<jasperReport xmlns="http://jasperreports.sourceforge.net/jasperreports" name="sub" pageWidth="260" pageHeight="842" columnWidth="260" leftMargin="0" rightMargin="0" topMargin="0" bottomMargin="0">
	<style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="9"/>
	<field name="name" class="java.lang.String"/>
	<columnHeader><band height="18"><staticText><reportElement mode="Opaque" backcolor="#DDDDDD" x="0" y="0" width="260" height="18"/><text><![CDATA[Item]]></text></staticText></band></columnHeader>
	<detail><band height="15"><textField><reportElement x="0" y="0" width="170" height="15"/><textFieldExpression><![CDATA[$F{name}]]></textFieldExpression></textField></band></detail>
</jasperReport>"##,
    )
    .unwrap();
    let with_subreport = template(|t| {
        let t = immediate(t);
        let (start, end) =
            (t.find("<componentElement>").unwrap(), t.find("</componentElement>").unwrap() + "</componentElement>".len());
        let subreport = r#"<subreport>
				<reportElement x="10" y="16" width="260" height="50"/>
				<dataSourceExpression><![CDATA[new net.sf.jasperreports.engine.data.JRMapCollectionDataSource($F{items})]]></dataSourceExpression>
				<subreportExpression><![CDATA["sub.jasper"]]></subreportExpression>
			</subreport>"#;
        format!("{}{subreport}{}", &t[..start], &t[end..])
    });
    let subreport = lines(&with_subreport, Some(&dir));
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(pages(&subreport), want, "{subreport:?}");
}

#[test]
fn a_detail_table_whose_own_height_does_not_fit_moves_whole() {
    // The same rule in the detail: the summary's content as the detail band (Immediate) under a
    // tall title. The table starts 10 points too low for its own height: it goes to the next
    // page whole (before, its header and first row were printed on the first page).
    let detail = |t: String| {
        let (s0, s1) = (t.find("<summary>").unwrap(), t.find("</summary>").unwrap() + "</summary>".len());
        let band = t[s0 + "<summary>".len()..s1 - "</summary>".len()].replacen(
            r#"<band height="160">"#,
            r#"<band height="160" splitType="Immediate">"#,
            1,
        );
        let t = format!("{}{}", &t[..s0], &t[s1..]);
        let (d0, d1) = (t.find("<detail>").unwrap(), t.find("</detail>").unwrap() + "</detail>".len());
        format!("{}<detail>{band}</detail>{}", &t[..d0], &t[d1..]).replacen(r#"<band height="24">"#, r#"<band height="230">"#, 1)
    };
    let all = lines(&template(detail), None);
    assert_eq!(
        pages(&all),
        [
            "header, summary, footer",
            "header, Item 01-17, footer",
            "header, Item 18-30, list, Note 01-03, footer",
            "header, Note 04-20, footer",
            "header, Note 21-24, end, footer",
        ],
        "{all:?}"
    );
}

#[test]
fn a_table_taller_than_the_room_on_an_empty_page_still_splits_there() {
    // A detail band as tall as the table in it (280), right under the title: nothing else is on
    // the page, so the table splits there rather than move whole and be cut off. Every row is
    // printed, once.
    let tall = |t: String| {
        let (c0, c1) =
            (t.find("<componentElement>").unwrap(), t.find("</componentElement>").unwrap() + "</componentElement>".len());
        let table = t[c0..c1].replacen(
            r#"<reportElement x="10" y="16" width="260" height="50"/>"#,
            r#"<reportElement x="10" y="0" width="260" height="280"/>"#,
            1,
        );
        let (s0, s1) = (t.find("<summary>").unwrap(), t.find("</summary>").unwrap() + "</summary>".len());
        let t = format!("{}{}", &t[..s0], &t[s1..]);
        let (d0, d1) = (t.find("<detail>").unwrap(), t.find("</detail>").unwrap() + "</detail>".len());
        format!("{}<detail><band height=\"280\">{table}</band></detail>{}", &t[..d0], &t[d1..])
    };
    let all = lines(&template(tall), None);
    let items: Vec<&str> = all.iter().map(|l| l.2.as_str()).filter(|t| t.starts_with("Item ")).collect();
    let want: Vec<String> = (1..=30).map(|n| format!("Item {n:02}")).collect();
    assert_eq!(items, want, "{all:?}");
}
