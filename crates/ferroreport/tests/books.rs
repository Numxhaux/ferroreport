//! Report books (`sectionType="Part"`): parts filled in order, each on pages of its own, parts
//! evaluated at Report or Group time filled later in their place, a table of contents from
//! the bookmarks of the parts, and the book's page numbers. The expected texts are what
//! JasperReports 6.20.6 prints for the same templates and rows.

use ferroreport::print::{PrintItem, PrintPage};
use ferroreport::{Format, Renderer};
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/book")
}

/// The lines of text of a page, their words separated by one space.
fn lines(page: &PrintPage) -> Vec<String> {
    fn walk(items: &[PrintItem], out: &mut Vec<String>) {
        for item in items {
            match item {
                PrintItem::Cell(_, inner) => walk(std::slice::from_ref(inner), out),
                PrintItem::Group(inner) => walk(inner, out),
                PrintItem::Text(t) => out.extend(t.lines.iter().map(|l| l.text.split_whitespace().collect::<Vec<_>>().join(" "))),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(&page.items, &mut out);
    out
}

fn fill(dir: &Path, template: &str, rows: serde_json::Value) -> ferroreport::Result<ferroreport::PrintDocument> {
    let source = std::fs::read_to_string(dir.join(template)).unwrap();
    let mut r = Renderer::new().resource_dir(dir);
    let report = r.parse(&source)?;
    let records = ferroreport::data::records_from_json(&report, &rows)?;
    r.fill(&report, &records, Default::default())
}

fn rows() -> serde_json::Value {
    serde_json::json!([{"name": "Alpha", "n": 1}, {"name": "skip", "n": 2}, {"name": "Beta", "n": 4}])
}

#[test]
fn parts_are_filled_in_order_with_the_values_of_their_time() {
    let doc = fill(&data(), "book.jrxml", rows()).unwrap();
    let pages: Vec<Vec<String>> = doc.pages.iter().map(lines).collect();
    assert_eq!(pages.len(), 6, "{pages:#?}");
    // The table of contents, evaluated at Report time, comes first, with the bookmarks of the
    // parts after it: their levels as they are (no empty level 2), their page from 0 counted
    // after it, and the book's values at its end.
    assert_eq!(
        pages[0],
        [
            "Contents toc R3 P1 T7 FBeta G3",
            "1 [Cover]",
            "0 -> 2",
            "3 [Cover deep]",
            "0 -> 2",
            "1 [GroupTime]",
            "1 -> 3",
            "3 [GroupTime deep]",
            "1 -> 3",
            "1 [Alpha]",
            "2 -> 4",
            "3 [Alpha deep]",
            "2 -> 4",
            "1 [Beta]",
            "3 -> 5",
            "3 [Beta deep]",
            "3 -> 5",
            "1 [Footer]",
            "4 -> 6",
            "3 [Footer deep]",
            "4 -> 6",
        ]
    );
    // The group header before any row is added; the part waiting for the group's end in its
    // place, with the values at that end; the detail without the part whose printWhen is
    // false; the footer at the end. Each part numbers its own pages; the master numbers count
    // the book's.
    assert_eq!(pages[1], ["Part Cover", "hdr R0 P1 Tnull FAlpha G0", "p1", "of 1", "m2/6"]);
    assert_eq!(pages[2], ["Part GroupTime", "grp R3 P1 T7 FBeta G3", "p1", "of 1", "m3/6"]);
    assert_eq!(pages[3], ["Part Alpha", "det R1 P1 T1 FAlpha G1", "p1", "of 1", "m4/6"]);
    assert_eq!(pages[4], ["Part Beta", "det R3 P1 T7 FBeta G3", "p1", "of 1", "m5/6"]);
    assert_eq!(pages[5], ["Part Footer", "ftr R3 P1 T7 FBeta G3", "p1", "of 1", "m6/6"]);
    // Each page has its part's size: the table of contents the book's, the others 400x300.
    assert_eq!(doc.pages[0].size(), None);
    assert!(doc.pages[1..].iter().all(|p| p.size() == Some((400.0, 300.0))));
}

#[test]
fn group_footers_and_group_parts_see_the_last_row_of_their_group() {
    let rows = serde_json::json!([
        {"name": "A1", "n": 1}, {"name": "A2", "n": 2}, {"name": "B1", "n": 4}, {"name": "B2", "n": 8}
    ]);
    let doc = fill(&data(), "book-groups.jrxml", rows).unwrap();
    let firsts: Vec<String> = doc.pages.iter().map(|p| lines(p)[..2].join(" | ")).collect();
    assert_eq!(
        firsts,
        [
            "Part CoverA1 | hdr R0 P1 Tnull FA1 G0",
            "Part GroupTimeA2 | grp R2 P1 T3 FA2 G2",
            "Part A1 | det R1 P1 T1 FA1 G1",
            "Part A2 | det R2 P1 T3 FA2 G2",
            "Part FooterA2 | ftr R2 P1 T3 FA2 G2",
            "Part CoverB1 | hdr R2 P1 T3 FB1 G0",
            "Part GroupTimeB2 | grp R4 P1 T15 FB2 G2",
            "Part B1 | det R3 P1 T7 FB1 G1",
            "Part B2 | det R4 P1 T15 FB2 G2",
            "Part FooterB2 | ftr R4 P1 T15 FB2 G2",
        ]
    );
    assert_eq!(lines(&doc.pages[9]).last().map(String::as_str), Some("m10/10"));
}

#[test]
fn a_book_without_bookmarks_gives_its_table_of_contents_no_rows() {
    let dir = std::env::temp_dir().join(format!("ferroreport-book-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for f in ["content.jrxml", "toc.jrxml"] {
        std::fs::copy(data().join(f), dir.join(f)).unwrap();
    }
    let book = std::fs::read_to_string(data().join("book.jrxml")).unwrap();
    let book = book.replace(r#"<property name="net.sf.jasperreports.print.create.bookmarks" value="true"/>"#, "");
    std::fs::write(dir.join("book.jrxml"), book).unwrap();
    let doc = fill(&dir, "book.jrxml", rows()).unwrap();
    assert_eq!(lines(&doc.pages[0]), ["Contents toc R3 P1 T7 FBeta G3"]);
    assert_eq!(doc.pages.len(), 6);
}

#[test]
fn bookmarks_without_an_anchor_are_listed_with_their_text() {
    let dir = std::env::temp_dir().join(format!("ferroreport-book-text-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for f in ["book.jrxml", "toc.jrxml"] {
        std::fs::copy(data().join(f), dir.join(f)).unwrap();
    }
    let content = std::fs::read_to_string(data().join("content.jrxml")).unwrap();
    let content = content.replace(r#"<anchorNameExpression><![CDATA[$P{Name} + " deep"]]></anchorNameExpression>"#, "");
    std::fs::write(dir.join("content.jrxml"), content).unwrap();
    let doc = fill(&dir, "book.jrxml", rows()).unwrap();
    let toc = lines(&doc.pages[0]);
    assert_eq!(toc[3], "3 [hdr R0 P1 Tnull FAlpha G0]", "{toc:#?}");
}

#[test]
fn pages_of_another_size_keep_it_in_pdf_and_when_streamed() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/79-report-book");
    let source = std::fs::read_to_string(fixture.join("report.jrxml")).unwrap();
    let rows: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(fixture.join("data.json")).unwrap()).unwrap();
    let mut r = Renderer::new().resource_dir(&fixture);
    let report = r.parse(&source).unwrap();
    let records = ferroreport::data::records_from_json(&report, &rows).unwrap();
    let doc = r.fill(&report, &records, Default::default()).unwrap();
    assert_eq!(doc.pages.len(), 6);
    // The summary is a landscape part.
    assert_eq!(doc.pages[5].size(), Some((842.0, 595.0)));
    let toc = lines(&doc.pages[0]);
    assert_eq!(
        toc[2..],
        ["Building", "3", "Fasteners", "3", "Paint", "3", "Tools", "3", "Installations", "5", "Plumbing", "5", "Electrical", "5"]
    );
    let pdf = r.to_pdf(&doc).unwrap();
    let text = String::from_utf8_lossy(&pdf);
    assert_eq!(text.matches("/MediaBox [0 0 595 842]").count(), 5, "five portrait pages");
    assert_eq!(text.matches("/MediaBox [0 0 842 595]").count(), 1, "one landscape page");
    // Rendered as rows arrive, to a PDF written as it goes: the same pages.
    let mut out = Vec::new();
    let json = serde_json::to_vec(&rows).unwrap();
    let stream = ferroreport::JsonRows::new(&report, std::io::Cursor::new(json));
    let stats = r.render_to(&report, Box::new(stream), Default::default(), Format::Pdf, &mut out).unwrap();
    assert_eq!(stats.pages, 6);
    let streamed = String::from_utf8_lossy(&out);
    assert_eq!(streamed.matches("/MediaBox [0 0 842 595]").count(), 1);
}

#[test]
fn a_part_evaluated_at_the_end_of_an_unknown_group_is_refused() {
    let book = std::fs::read_to_string(data().join("book.jrxml")).unwrap();
    let book = book.replace(r#"evaluationGroup="g""#, r#"evaluationGroup="nope""#);
    let err = ferroreport::parse(&book).unwrap_err().to_string();
    assert!(err.contains("evaluationGroup=\"nope\""), "{err}");
}
